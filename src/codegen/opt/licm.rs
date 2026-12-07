//! 机器 IR 上的循环不变量外提（同 LLVM 的 MachineLICM）：`lla` / `li` / 只读不变量的纯指令每轮都一样，提到前置头块。
//!
//! 循环由回边认出来（`b → h` 且 `h` 支配 `b`），从小到大做（内层先提、外层再把它们接着往外提）。落点只用**现成的**
//! 前置头块：循环外唯一的前驱且它只有这一个后继（isel 已切开关键边，多数循环有）；没有就跳过。
//!
//! ⚠ 寄存器压力（同 MachineLICM 对便宜指令的 `CanCauseHighRegPressure`）：regalloc2 不会把常量重新物化，提出去的
//! 值在整个循环里都活着，挤出溢出就得不偿失。所以先算循环里整数寄存器的最大压力，提完不超过 [`INT_BUDGET`]；
//! 循环里有调用的，跨调用活着的再加上提出去的不超过 [`CALL_BUDGET`]（只剩被调者保存寄存器）。放不下全部就按
//! 每轮省下的条数挑一部分（`lla` 与要 `lui + addi` 的 `li` 优先）。
//! 浮点值不受这个限制之外的影响：只数整数类的。
//!
//! ⛔ 不提的：只当块实参传走的常量（`li` / `lla` / 栈地址这类不读虚拟寄存器的）（提出去照样要一条 `mv` 传参，省不下还白占寄存器）、
//! 有固定寄存器约束的（实参、返回值）、相对当前 `sp` 的出参区地址（动态 alloca 会挪 `sp`）、
//! 访存与有副作用的（[`MInst::pure`] 之外的）。纯指令在 RISC-V 上都不会陷入（除零也不陷入），投机执行无妨。
use super::{DomTree, MInst, MOp, Pipeline, R};
use crate::codegen::mir::{Base, MBlock, Rule};
use crate::regalloc::{RegClass, VReg};

/// 提完之后循环里同时活着的整数虚拟寄存器最多这么多（可分配的整数寄存器共 26 个：同 MachineLICM 按寄存器类的压力上限）。
const INT_BUDGET: usize = 26;
/// 循环里有调用：跨调用活着的整数值最多这么多（被调者保存的 `s0..s11`，`s0` 可能是帧指针）。
const CALL_BUDGET: usize = 10;

/// 一个自然循环：头块与全部块（含头块）。
struct NaturalLoop {
    header: usize,
    body: Vec<bool>,
    size: usize,
}

impl Pipeline<'_> {
    /// 外提全部循环的不变量；提了任何东西回 true。
    pub(super) fn licm(&mut self, dom: &DomTree) -> bool {
        // 前驱表（`MBlock::preds` 要到 `MFunc::new` 才填）
        let mut preds = vec![Vec::new(); self.blocks.len()];
        for (b, blk) in self.blocks.iter().enumerate() {
            for s in &blk.succs {
                preds[s.index()].push(b);
            }
        }
        let mut loops = self.loops(dom, &preds);
        loops.sort_by_key(|l| l.size);
        let mut any = false;
        for l in &loops {
            any |= self.hoist_loop(l, &preds);
        }
        any
    }

    /// 由回边认出自然循环（同一头块的几条回边合成一个）。
    fn loops(&self, dom: &DomTree, preds: &[Vec<usize>]) -> Vec<NaturalLoop> {
        let n = self.blocks.len();
        let mut by_header: Vec<Option<Vec<usize>>> = vec![None; n];
        for (b, blk) in self.blocks.iter().enumerate() {
            for s in &blk.succs {
                let h = s.index();
                if dom.dominates(h, b) {
                    by_header[h].get_or_insert_with(Vec::new).push(b);
                }
            }
        }
        let mut out = Vec::new();
        for (h, latches) in by_header.into_iter().enumerate() {
            let Some(latches) = latches else { continue };
            let mut body = vec![false; n];
            body[h] = true;
            let mut work = latches;
            while let Some(b) = work.pop() {
                if body[b] || !dom.dominates(h, b) {
                    continue;
                }
                body[b] = true;
                work.extend(preds[b].iter().copied());
            }
            let size = body.iter().filter(|&&x| x).count();
            out.push(NaturalLoop { header: h, body, size });
        }
        out
    }

    /// 现成的前置头块：头块在循环外唯一的前驱，且它只有这一个后继。
    fn preheader(&self, l: &NaturalLoop, preds: &[Vec<usize>]) -> Option<usize> {
        let mut outside = preds[l.header].iter().copied().filter(|&p| !l.body[p]);
        let p = outside.next()?;
        (outside.next().is_none() && self.blocks[p].succs.len() == 1).then_some(p)
    }

    /// 能提的指令：纯、定义一个无约束的虚拟寄存器、用的都不带固定约束、不是相对当前 `sp` 的地址。
    fn hoistable(i: &MInst) -> bool {
        i.pure() && i.def().is_some() && i.use_rules.iter().all(|r| matches!(r, Rule::Any)) && !matches!(i.op, MOp::Addr(Base::Outgoing, _))
    }

    fn hoist_loop(&mut self, l: &NaturalLoop, preds: &[Vec<usize>]) -> bool {
        let Some(pre) = self.preheader(l, preds) else { return false };
        // 循环里定义的虚拟寄存器（块参数与指令定义）
        let mut inside = vec![false; self.vregs];
        for blk in self.blocks.iter().enumerate().filter(|(b, _)| l.body[*b]).map(|(_, blk)| blk) {
            for v in &blk.params {
                inside[v.vreg()] = true;
            }
            for r in blk.insts.iter().flat_map(|i| &i.defs) {
                if let R::V(v) = r {
                    inside[v.vreg()] = true;
                }
            }
        }
        // 被指令读到的（不只是当块实参传走）：常量（`li` / `lla` / `addi v, zero, 0`，不读虚拟寄存器的）只当实参用的，
        // 提出去照样要一条 `mv` 传参，白占寄存器
        let mut read = vec![false; self.vregs];
        for r in self.blocks.iter().flat_map(|b| b.insts.iter().flat_map(|i| &i.uses)) {
            if let R::V(v) = r {
                read[v.vreg()] = true;
            }
        }
        // 按块序挑不变量（定义先于使用：块内顺序走；跨块的靠反复扫到不再变）
        let mut picked: Vec<(usize, usize)> = Vec::new();
        let mut changed = true;
        while changed {
            changed = false;
            for b in (0..self.blocks.len()).filter(|&b| l.body[b]) {
                for (k, i) in self.blocks[b].insts.iter().enumerate() {
                    let Some(d) = i.def() else { continue };
                    if !inside[d.vreg()] || !Self::hoistable(i) || (i.uses.iter().all(|r| matches!(r, R::P(_))) && !read[d.vreg()]) {
                        continue;
                    }
                    if i.uses.iter().all(|r| match r {
                        R::V(v) => !inside[v.vreg()],
                        R::P(_) => true,
                    }) {
                        inside[d.vreg()] = false;
                        picked.push((b, k));
                        changed = true;
                    }
                }
            }
        }
        if picked.is_empty() {
            return false;
        }
        // 压力：提出去的整数值在整个循环里都活着；放不下全部就按收益挑（两条指令的常量 > 其余常量 > 其余，
        // 依赖没提的不提；同样的常量算一个，搬过去后块内 CSE 会并掉）
        let (max, across) = self.pressure(l);
        let mut room = INT_BUDGET.saturating_sub(max);
        if let Some(across) = across {
            room = room.min(CALL_BUDGET.saturating_sub(across));
        }
        let picked = self.within_budget(&picked, room);
        if picked.is_empty() {
            return false;
        }
        // 搬：按挑的顺序（依赖在前）插到前置头块的终结指令之前
        let mut moved = Vec::with_capacity(picked.len());
        let mut taken: Vec<Vec<usize>> = vec![Vec::new(); self.blocks.len()];
        for &(b, k) in &picked {
            moved.push(self.blocks[b].insts[k].clone());
            taken[b].push(k);
        }
        for (b, ks) in taken.iter_mut().enumerate() {
            if ks.is_empty() {
                continue;
            }
            ks.sort_unstable();
            let mut k = 0;
            self.blocks[b].insts.retain(|_| {
                let keep = ks.binary_search(&k).is_err();
                k += 1;
                keep
            });
        }
        let at = self.blocks[pre].insts.len().saturating_sub(1);
        self.blocks[pre].insts.splice(at..at, moved);
        true
    }

    /// 从挑好的不变量（依赖在前）里留下整数类至多占 `room` 个寄存器的一批，仍按依赖在前的次序。
    fn within_budget(&self, picked: &[(usize, usize)], room: usize) -> Vec<(usize, usize)> {
        let inst = |&(b, k): &(usize, usize)| &self.blocks[b].insts[k];
        let constant = |i: &MInst| i.uses.iter().all(|r| matches!(r, R::P(_)));
        // 每轮省下的指令条数
        let cost = |i: &MInst| match i.op {
            MOp::La(..) => 2,
            MOp::Li(v) if !(-2048..2048).contains(&v) && v & 0xfff != 0 => 2,
            _ => 1,
        };
        let rank = |i: &MInst| match (constant(i), cost(i)) {
            (true, 2) => 0,
            (true, _) => 1,
            _ => 2,
        };
        let mut order: Vec<usize> = (0..picked.len()).collect();
        order.sort_by_key(|&j| rank(inst(&picked[j])));
        let defs: std::collections::HashMap<VReg, usize> = picked.iter().enumerate().filter_map(|(j, p)| inst(p).def().map(|d| (d, j))).collect();
        let mut keep = vec![false; picked.len()];
        let mut consts = std::collections::HashSet::new();
        let mut used = 0;
        for j in order {
            let i = inst(&picked[j]);
            // 依赖的循环内定义都得一起提
            if !i.uses.iter().all(|r| !matches!(r, R::V(v) if defs.get(v).is_some_and(|&d| !keep[d]))) {
                continue;
            }
            let int = i.def().is_some_and(|v| is_int(&v));
            let fresh = !constant(i) || consts.insert((i.op.clone(), i.uses.clone()));
            if int && fresh {
                if used == room {
                    continue;
                }
                used += 1;
            }
            keep[j] = true;
        }
        picked.iter().zip(&keep).filter(|&(_, &k)| k).map(|(&p, _)| p).collect()
    }

    /// 循环里同时活着的整数虚拟寄存器最多几个；有调用的话，再给出跨调用活着的最多几个。
    fn pressure(&self, l: &NaturalLoop) -> (usize, Option<usize>) {
        let live_out = live_out(self.blocks, self.vregs);
        let (mut max, mut across) = (0, None::<usize>);
        for b in (0..self.blocks.len()).filter(|&b| l.body[b]) {
            let mut live = live_out[b].clone();
            let mut count = live.count();
            for i in self.blocks[b].insts.iter().rev() {
                for r in &i.defs {
                    if let R::V(v) = r
                        && is_int(v)
                        && live.remove(v.vreg())
                    {
                        count -= 1;
                    }
                }
                if matches!(i.op, MOp::Call(_)) {
                    across = Some(across.unwrap_or(0).max(count));
                }
                for r in &i.uses {
                    if let R::V(v) = r
                        && is_int(v)
                        && live.insert(v.vreg())
                    {
                        count += 1;
                    }
                }
                max = max.max(count);
            }
        }
        (max, across)
    }
}

fn is_int(v: &VReg) -> bool {
    v.class() == RegClass::Int
}

/// 虚拟寄存器的位集。
#[derive(Clone)]
struct Set(Vec<u64>);

impl Set {
    fn new(n: usize) -> Self {
        Self(vec![0; n.div_ceil(64)])
    }

    fn has(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 != 0
    }

    /// 加进来；原先没有回 true。
    fn insert(&mut self, i: usize) -> bool {
        let had = self.has(i);
        self.0[i / 64] |= 1 << (i % 64);
        !had
    }

    /// 拿掉；原先有回 true。
    fn remove(&mut self, i: usize) -> bool {
        let had = self.has(i);
        self.0[i / 64] &= !(1 << (i % 64));
        had
    }

    fn count(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
}

/// 各块出口活着的整数虚拟寄存器（后继的入口活跃 ∪ 传给后继的实参；块参数在本块定义）。
fn live_out(blocks: &[MBlock], vregs: usize) -> Vec<Set> {
    let n = blocks.len();
    // 各块：入口前就要的（先用后定义）与本块定义的
    let (mut gen_, mut kill) = (vec![Set::new(vregs); n], vec![Set::new(vregs); n]);
    for (b, blk) in blocks.iter().enumerate() {
        for v in blk.params.iter().filter(|v| is_int(v)) {
            kill[b].insert(v.vreg());
        }
        for i in &blk.insts {
            for r in &i.uses {
                if let R::V(v) = r
                    && is_int(v)
                    && !kill[b].has(v.vreg())
                {
                    gen_[b].insert(v.vreg());
                }
            }
            for r in &i.defs {
                if let R::V(v) = r
                    && is_int(v)
                {
                    kill[b].insert(v.vreg());
                }
            }
        }
        for v in blk.args.iter().flatten().filter(|v| is_int(v)) {
            if !kill[b].has(v.vreg()) {
                gen_[b].insert(v.vreg());
            }
        }
    }
    let mut live_in = gen_;
    let mut out = vec![Set::new(vregs); n];
    let mut changed = true;
    while changed {
        changed = false;
        for b in (0..n).rev() {
            let mut o = Set::new(vregs);
            for v in blocks[b].args.iter().flatten().filter(|v| is_int(v)) {
                o.insert(v.vreg());
            }
            for s in &blocks[b].succs {
                for (x, y) in o.0.iter_mut().zip(&live_in[s.index()].0) {
                    *x |= y;
                }
            }
            for (k, (&x, y)) in o.0.iter().zip(live_in[b].0.iter_mut()).enumerate() {
                let add = x & !kill[b].0[k] & !*y;
                if add != 0 {
                    *y |= add;
                    changed = true;
                }
            }
            out[b] = o;
        }
    }
    out
}
