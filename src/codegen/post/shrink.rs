//! 收缩包装（同 LLVM ShrinkWrap）：序言 / 尾声不一定放在入口与每个返回处，而是挪到真正用到栈帧的那一段的
//! 支配点（Save）与后支配点（Restore）。`if (n < 2) return n;` 一类早退的路径就不用开帧、存取 `ra` / `s*`。
//!
//! 用到栈帧的块：读写 `sp` / `ra` / 要保存的寄存器、有调用，或有这一层认不出的指令（[`eff`] 给 `None`）；
//! 终结指令读要保存的寄存器的也算。
//!
//! Save = 这些块的最近公共支配者，Restore = 最近公共后支配者；要求（同 ShrinkWrap）Save 支配 Restore、
//! Restore 后支配 Save、两者都不在环里（不然每轮都开一次帧）。Restore 的终结指令不许读要恢复的寄存器
//! （尾声放在它前面）。⛔ 帧指针、可变参数的函数不做（序言不止存寄存器）。
//!
//! 做法：入口块最前面的序言挪到 Save 最前面；各返回块（`ret` / 尾调用）末尾的尾声删掉，在 Restore 的终结指令前
//! 放一份。从 Save 出发的路都经过 Restore，所以开了帧的都恰好收一次；没经过 Save 的路上根本没开帧。
use super::copy::{eff, term_reads, Set};
use super::{PFunc, Term};

/// 块太多就不做（支配树与成环判断都是平方级的）。
const MAX_BLOCKS: usize = 2000;

impl PFunc {
    /// `prologue` / `epilogue`：序言与一份尾声的条数；`saved`：序言存的寄存器（含 `ra`）。
    pub(super) fn shrink_wrap(&mut self, prologue: usize, saved: Set) {
        let n = self.blocks.len();
        let Some(&entry) = self.layout.first() else { return };
        if prologue == 0 || n > MAX_BLOCKS || self.blocks[entry].insts.len() < prologue {
            return;
        }
        let clob = Self::clobbered();
        // sp、ra 与要保存的
        let frame = saved | 1 << 1 | 1 << 2;
        let live: Vec<bool> = {
            let mut l = vec![false; n];
            for &b in &self.layout {
                l[b] = true;
            }
            l
        };
        let mut needs = vec![false; n];
        for &b in &self.layout {
            let blk = &self.blocks[b];
            let body = match &blk.term {
                Term::Ret | Term::Tail(_) => blk.insts.len().saturating_sub(self.epilogue),
                _ => blk.insts.len(),
            };
            let start = if b == entry { prologue } else { 0 };
            needs[b] = blk.insts[start.min(body)..body].iter().any(|i| eff(i, clob).is_none_or(|(r, w)| (r | w) & frame != 0)) || term_reads(&blk.term) & frame != 0;
        }
        if needs[entry] || !needs.iter().any(|&x| x) {
            return;
        }
        let succs: Vec<Vec<usize>> = (0..n).map(|b| if live[b] { self.blocks[b].term.targets() } else { Vec::new() }).collect();
        let mut preds = vec![Vec::new(); n];
        for (b, ss) in succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(b);
            }
        }
        // 后支配：加一个虚拟出口（编号 n），返回 / 尾调用 / 不出代码的块连过去
        let mut rsuccs = preds.clone();
        rsuccs.push(Vec::new());
        let mut rpreds = succs.clone();
        rpreds.push(Vec::new());
        for &b in &self.layout {
            if succs[b].is_empty() {
                rsuccs[n].push(b);
                rpreds[b].push(n);
            }
        }
        let dom = idoms(entry, &succs, &preds);
        let pdom = idoms(n, &rsuccs, &rpreds);
        let needing: Vec<usize> = self.layout.iter().copied().filter(|&b| needs[b]).collect();
        let Some(save) = needing.iter().try_fold(needing[0], |a, &b| common(&dom, a, b)) else { return };
        let Some(restore) = needing.iter().try_fold(needing[0], |a, &b| common(&pdom, a, b)) else { return };
        if restore == n || save == entry || !dominates(&dom, save, restore) || !dominates(&pdom, restore, save) {
            return;
        }
        if cyclic(save, &succs) || cyclic(restore, &succs) || term_reads(&self.blocks[restore].term) & frame != 0 {
            return;
        }
        // 搬：序言
        let pro: Vec<_> = self.blocks[entry].insts.drain(..prologue).collect();
        let mut epi = None;
        for &b in &self.layout {
            if matches!(self.blocks[b].term, Term::Ret | Term::Tail(_)) {
                let len = self.blocks[b].insts.len();
                let e: Vec<_> = self.blocks[b].insts.drain(len - self.epilogue..).collect();
                epi.get_or_insert(e);
            }
        }
        let Some(epi) = epi else { return };
        self.blocks[save].insts.splice(0..0, pro);
        self.blocks[restore].insts.extend(epi);
    }
}

/// 直接支配者（Cooper–Harvey–Kennedy；走不到的是 `None`）。
fn idoms(root: usize, succs: &[Vec<usize>], preds: &[Vec<usize>]) -> Vec<Option<usize>> {
    let n = succs.len();
    let mut post = Vec::with_capacity(n);
    let mut seen = vec![false; n];
    let mut stack = vec![(root, 0usize)];
    seen[root] = true;
    while let Some((b, k)) = stack.last_mut() {
        let b = *b;
        if let Some(&s) = succs[b].get(*k) {
            *k += 1;
            if !seen[s] {
                seen[s] = true;
                stack.push((s, 0));
            }
        } else {
            post.push(b);
            stack.pop();
        }
    }
    let mut order = vec![usize::MAX; n];
    for (k, &b) in post.iter().enumerate() {
        order[b] = k;
    }
    let mut idom = vec![None; n];
    idom[root] = Some(root);
    let mut changed = true;
    while changed {
        changed = false;
        for &b in post.iter().rev().filter(|&&b| b != root) {
            let mut new = None;
            for &p in preds[b].iter().filter(|&&p| idom[p].is_some()) {
                new = Some(match new {
                    None => p,
                    Some(q) => {
                        let (mut x, mut y) = (p, q);
                        while x != y {
                            while order[x] < order[y] {
                                x = idom[x].unwrap_or(root);
                            }
                            while order[y] < order[x] {
                                y = idom[y].unwrap_or(root);
                            }
                        }
                        x
                    }
                });
            }
            if new.is_some() && idom[b] != new {
                idom[b] = new;
                changed = true;
            }
        }
    }
    idom
}

/// `a` 支配 `b`（顺着 `b` 的直接支配者往上找）。
fn dominates(idom: &[Option<usize>], a: usize, b: usize) -> bool {
    let mut x = b;
    loop {
        if x == a {
            return true;
        }
        match idom[x] {
            Some(p) if p != x => x = p,
            _ => return false,
        }
    }
}

/// 最近公共支配者。
fn common(idom: &[Option<usize>], a: usize, b: usize) -> Option<usize> {
    idom[a]?;
    idom[b]?;
    let mut x = a;
    loop {
        if dominates(idom, x, b) {
            return Some(x);
        }
        match idom[x] {
            Some(p) if p != x => x = p,
            _ => return None,
        }
    }
}

/// `b` 在环里：从它的后继出发走得回它。
fn cyclic(b: usize, succs: &[Vec<usize>]) -> bool {
    let mut seen = vec![false; succs.len()];
    let mut stack: Vec<usize> = succs[b].clone();
    while let Some(x) = stack.pop() {
        if x == b {
            return true;
        }
        if !std::mem::replace(&mut seen[x], true) {
            stack.extend(succs[x].iter().copied());
        }
    }
    false
}
