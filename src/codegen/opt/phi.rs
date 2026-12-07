//! 平凡的块参数（同 SSA 里删平凡 phi，以及 SCCP 对 phi 的常数传播）：每条进来的边传的都是同一个值
//! （或者就是这个参数自己，回边上原样传回）⇒ 参数换成那个值；都是同一个常数 ⇒ 本块开头 `li` 一条，交给化简传播。
//! 参数连同每条边上的实参一起删掉。
//!
//! ⭐ 为什么在机器 IR 上做：宽整数拆成字之后才看得出来。i64 的 phi 各边的值不同，但低字常常处处是 0
//! （符号位 `x & 0x8000…0` 的低字），按字拆开的块参数就是平凡的；不删它就白占一个寄存器跨块活着。
use super::{MInst, MOp, Pipeline, R};

impl Pipeline<'_> {
    /// 删一遍平凡的块参数。回：删过。
    pub(super) fn trivial_params(&mut self) -> bool {
        let mut into = vec![Vec::new(); self.blocks.len()];
        for (p, blk) in self.blocks.iter().enumerate() {
            for (s, t) in blk.succs.iter().enumerate() {
                into[t.index()].push((p, s));
            }
        }
        let mut changed = false;
        // ⛔ 入口块的参数由入口取参定义，不动
        for b in 1..self.blocks.len() {
            if into[b].is_empty() {
                continue;
            }
            for j in (0..self.blocks[b].params.len()).rev() {
                let param = self.blocks[b].params[j];
                let mut same: Option<R> = None;
                let mut trivial = true;
                for &(p, s) in &into[b] {
                    let Some(&a) = self.blocks[p].args.get(s).and_then(|args| args.get(j)) else {
                        trivial = false;
                        break;
                    };
                    let r = self.rename.resolve(R::V(a), false);
                    if r == R::V(param) {
                        continue;
                    }
                    // 常数按值比（不同的 `li` 定义同一个数也算同一个）
                    let key = match self.known.constant(r) {
                        Some(0) => R::ZERO,
                        _ => r,
                    };
                    match same {
                        None => same = Some(key),
                        Some(x) if x == key || self.known.constant(x).is_some_and(|k| Some(k) == self.known.constant(key)) => {}
                        Some(_) => {
                            trivial = false;
                            break;
                        }
                    }
                }
                let (true, Some(v)) = (trivial, same) else { continue };
                match (v, self.known.constant(v)) {
                    // 常数：本块开头定义它（化简会把用处换成常数，`li` 没人用了由 dce 收掉）
                    (_, Some(k)) => {
                        self.blocks[b].insts.insert(0, MInst::new(MOp::Li(k), &[R::V(param)], &[]));
                    }
                    (R::V(_), None) => self.rename.insert(param, v),
                    (R::P(_), None) => continue,
                }
                self.blocks[b].params.remove(j);
                for &(p, s) in &into[b] {
                    self.blocks[p].args[s].remove(j);
                }
                changed = true;
            }
        }
        changed
    }
}
