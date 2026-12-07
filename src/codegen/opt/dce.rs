//! 删死代码（标记—清扫，同 LLVM 的 ADCE 对 phi 的处理）：从有作用的指令出发标出活的虚拟寄存器，
//! 没被标到的纯指令删掉，没被标到的块参数连同各前驱传给它的实参一起删掉。
//!
//! ⭐ 为什么要标记—清扫而不是「没人用就删」：宽整数拆成字之后，循环里常有只在自己身上转圈的块参数
//! （i64 的余数 `r` 下一轮只用 `r << 32`，高字传进来、原样再传出去，谁也不读），按使用计数它永远「有人用」。
//!
//! 根：非纯指令（访存、调用、终结指令……）读的，以及定义了物理寄存器的纯指令读的。
//! 传播：活的寄存器由指令定义 ⇒ 那条指令读的都活；是块参数 ⇒ 每个前驱跳过来时同一位置的实参活。
//! ⛔ 入口块的参数不动（没有前驱传实参，由入口取参定义）。
use super::{Pipeline, R};
use crate::regalloc::VReg;

/// 一个虚拟寄存器的定义处。
#[derive(Clone, Copy)]
enum Def {
    None,
    /// （块, 第几条指令）
    Inst(usize, usize),
    /// （块, 第几个参数）
    Param(usize, usize),
}

impl Pipeline<'_> {
    pub(super) fn dce(&mut self) {
        let mut def = vec![Def::None; self.vregs];
        for (b, blk) in self.blocks.iter().enumerate() {
            for (j, v) in blk.params.iter().enumerate() {
                def[v.vreg()] = Def::Param(b, j);
            }
            for (k, i) in blk.insts.iter().enumerate() {
                for r in &i.defs {
                    if let R::V(v) = r {
                        def[v.vreg()] = Def::Inst(b, k);
                    }
                }
            }
        }
        // 每个块的前驱边：（前驱, 第几个后继）
        let mut into = vec![Vec::new(); self.blocks.len()];
        for (p, blk) in self.blocks.iter().enumerate() {
            for (s, t) in blk.succs.iter().enumerate() {
                into[t.index()].push((p, s));
            }
        }
        let mut live = vec![false; self.vregs];
        let mut work: Vec<VReg> = Vec::new();
        let mark = |v: VReg, live: &mut Vec<bool>, work: &mut Vec<VReg>| {
            if !std::mem::replace(&mut live[v.vreg()], true) {
                work.push(v);
            }
        };
        for (b, blk) in self.blocks.iter().enumerate() {
            for i in &blk.insts {
                if !i.pure() || i.defs.iter().any(|r| matches!(r, R::P(_))) {
                    for r in &i.uses {
                        if let R::V(v) = r {
                            mark(*v, &mut live, &mut work);
                        }
                    }
                }
            }
            // 入口块的参数：当它们活着（不删）
            if b == 0 {
                for &v in &blk.params {
                    mark(v, &mut live, &mut work);
                }
            }
        }
        while let Some(v) = work.pop() {
            match def[v.vreg()] {
                Def::None => {}
                Def::Inst(b, k) => {
                    for r in &self.blocks[b].insts[k].uses {
                        if let R::V(u) = r {
                            mark(*u, &mut live, &mut work);
                        }
                    }
                }
                Def::Param(b, j) => {
                    for &(p, s) in &into[b] {
                        if let Some(&a) = self.blocks[p].args.get(s).and_then(|args| args.get(j)) {
                            mark(a, &mut live, &mut work);
                        }
                    }
                }
            }
        }
        // 清扫：纯指令、块参数与对应的实参
        for b in 0..self.blocks.len() {
            self.blocks[b].insts.retain(|i| !i.pure() || i.defs.iter().any(|r| matches!(r, R::V(v) if live[v.vreg()]) || matches!(r, R::P(_))));
            if b == 0 {
                continue;
            }
            let keep: Vec<bool> = self.blocks[b].params.iter().map(|v| live[v.vreg()]).collect();
            if keep.iter().all(|&k| k) {
                continue;
            }
            let mut j = 0;
            self.blocks[b].params.retain(|_| {
                j += 1;
                keep[j - 1]
            });
            for &(p, s) in &into[b] {
                let mut j = 0;
                self.blocks[p].args[s].retain(|_| {
                    j += 1;
                    keep[j - 1]
                });
            }
        }
    }
}
