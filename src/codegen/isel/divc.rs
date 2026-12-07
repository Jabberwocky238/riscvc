//! 除以常数（≤ 32 位）：不出除法指令（同 LLVM 的 BuildUDIV / BuildSDIV / BuildSDIVPow2）。
//!
//! | 除数 | 商 | 余数 |
//! | --- | --- | --- |
//! | 无符号 2ᵏ | `srli x, k` | `andi x, 2ᵏ − 1` |
//! | 有符号 ±2ᵏ | `(x + 偏置) >> k`，偏置 = 负数时的 `2ᵏ − 1`（再取负） | `x − ((x + 偏置) & −2ᵏ)` |
//! | 其他 | `mulhu` / `mulh` 乘魔数 + 移位（魔数同 LLVM 的 `{Uns,S}ignedDivisionByConstantInfo`） | `x − 商 · c` |
//!
//! 魔数要 `mulhu` / `mulh`（Zmmul）；没有就只做 2 的幂。
//!
//! i64 的无符号除 / 余以常数（[`Isel::wide_udivrem_const`]）同 LLVM 的 `expandUDIVREMByConstantViaUREMDecomposition`：
//! 除数去掉 2 的幂后若有块宽 W 使 2ᵂ mod d = 1（或 d − 1），把被除数切成 W 位的块相加（或交替加减），
//! 和对 d 取 32 位余数就是余数；商 = (被除数 − 余数) · d⁻¹ mod 2⁶⁴。不合条件的仍调 `__udivdi3` / `__umoddi3`。
use super::{Isel, R};
use crate::feature::Zmmul;
use crate::ir::BinOp;
use crate::isa::Rv32i as IOp;

/// 无符号除以 `d` 的魔数（[`Udiv::new`]）。
struct Udiv {
    magic: u32,
    pre: u32,
    post: u32,
    add: bool,
}

impl Udiv {
    /// 同 LLVM 的 `UnsignedDivisionByConstantInfo::get`（Hacker's Delight 的 magicu2）：被除数的高 `lz` 位已知是 0。
    fn new(d: u32, lz: u32) -> Self {
        let all = if lz == 0 { u32::MAX } else { u32::MAX >> lz };
        let (min, max) = (1u32 << 31, u32::MAX >> 1);
        let nc = all.wrapping_sub(all.wrapping_add(1).wrapping_sub(d) % d);
        let mut p = 31;
        let (mut q1, mut r1) = (min / nc, min % nc);
        let (mut q2, mut r2) = (max / d, max % d);
        let mut add = false;
        loop {
            p += 1;
            if r1 >= nc - r1 {
                q1 = q1.wrapping_shl(1).wrapping_add(1);
                r1 = r1.wrapping_shl(1).wrapping_sub(nc);
            } else {
                q1 = q1.wrapping_shl(1);
                r1 = r1.wrapping_shl(1);
            }
            if r2.wrapping_add(1) >= d - r2 {
                add |= q2 >= max;
                q2 = q2.wrapping_shl(1).wrapping_add(1);
                r2 = r2.wrapping_shl(1).wrapping_add(1).wrapping_sub(d);
            } else {
                add |= q2 >= min;
                q2 = q2.wrapping_shl(1);
                r2 = r2.wrapping_shl(1).wrapping_add(1);
            }
            let delta = d - 1 - r2;
            if !(p < 64 && (q1 < delta || (q1 == delta && r1 == 0))) {
                break;
            }
        }
        // 要加法修正、除数又是偶数 ⇒ 先把除数的 2 的幂移掉再算（结果不再要修正）
        if add && d & 1 == 0 {
            let pre = d.trailing_zeros();
            return Self { pre, ..Self::new(d >> pre, lz + pre) };
        }
        let post = p - 32;
        Self { magic: q2.wrapping_add(1), pre: 0, post: if add { post - 1 } else { post }, add }
    }
}

/// 有符号除以 `d` 的魔数与移位（[`Sdiv::new`]）。
struct Sdiv {
    magic: i32,
    shift: u32,
}

impl Sdiv {
    /// 同 LLVM 的 `SignedDivisionByConstantInfo::get`。
    fn new(d: i32) -> Self {
        let ad = d.unsigned_abs();
        let min = 1u32 << 31;
        let t = min + (d.cast_unsigned() >> 31);
        let anc = t - 1 - t % ad;
        let mut p = 31;
        let (mut q1, mut r1) = (min / anc, min % anc);
        let (mut q2, mut r2) = (min / ad, min % ad);
        loop {
            p += 1;
            q1 = q1.wrapping_shl(1);
            r1 = r1.wrapping_shl(1);
            if r1 >= anc {
                q1 = q1.wrapping_add(1);
                r1 = r1.wrapping_sub(anc);
            }
            q2 = q2.wrapping_shl(1);
            r2 = r2.wrapping_shl(1);
            if r2 >= ad {
                q2 = q2.wrapping_add(1);
                r2 = r2.wrapping_sub(ad);
            }
            let delta = ad - r2;
            if !(q1 < delta || (q1 == delta && r1 == 0)) {
                break;
            }
        }
        let magic = q2.wrapping_add(1).cast_signed();
        Self { magic: if d < 0 { magic.wrapping_neg() } else { magic }, shift: p - 32 }
    }
}

impl Isel<'_> {
    /// 无符号的商（`x` 的高 `lz` 位已知是 0）。
    fn udiv_const(&mut self, x: R, d: u32, lz: u32) -> Option<R> {
        match d {
            0 => None,
            1 => Some(x),
            d if d.is_power_of_two() => Some(self.ri(IOp::Srli, x, d.trailing_zeros().cast_signed())),
            // 被除数比除数小（高位已知是 0）⇒ 商是 0 或 1
            d if !self.has(&Zmmul::Mulhu) || d >= 1 << 31 => {
                let k = self.li(d.cast_signed());
                let lt = self.rr(IOp::Sltu, x, k);
                (d >= 1 << 31).then(|| self.ri(IOp::Xori, lt, 1))
            }
            d => {
                let u = Udiv::new(d, lz);
                let q = if u.pre > 0 { self.ri(IOp::Srli, x, u.pre.cast_signed()) } else { x };
                let m = self.li(u.magic.cast_signed());
                let mut q = self.rr(Zmmul::Mulhu, q, m);
                if u.add {
                    let npq = self.rr(IOp::Sub, x, q);
                    let npq = self.ri(IOp::Srli, npq, 1);
                    q = self.rr(IOp::Add, npq, q);
                }
                Some(if u.post > 0 { self.ri(IOp::Srli, q, u.post.cast_signed()) } else { q })
            }
        }
    }

    /// 有符号的商（`x` 已符号扩展到 32 位）。
    fn sdiv_const(&mut self, x: R, d: i32) -> Option<R> {
        match d {
            0 | i32::MIN => None,
            1 => Some(x),
            -1 => Some(self.rr(IOp::Sub, R::ZERO, x)),
            d if d.unsigned_abs().is_power_of_two() => {
                let k = d.unsigned_abs().trailing_zeros().cast_signed();
                let biased = self.sdiv_bias(x, k);
                let q = self.ri(IOp::Srai, biased, k);
                Some(if d < 0 { self.rr(IOp::Sub, R::ZERO, q) } else { q })
            }
            _ if !self.has(&Zmmul::Mulh) => None,
            d => {
                let Sdiv { magic, shift } = Sdiv::new(d);
                let m = self.li(magic);
                let mut q = self.rr(Zmmul::Mulh, x, m);
                if d > 0 && magic < 0 {
                    q = self.rr(IOp::Add, q, x);
                } else if d < 0 && magic > 0 {
                    q = self.rr(IOp::Sub, q, x);
                }
                if shift > 0 {
                    q = self.ri(IOp::Srai, q, shift.cast_signed());
                }
                let t = self.ri(IOp::Srli, q, 31);
                Some(self.rr(IOp::Add, q, t))
            }
        }
    }

    /// `x + 偏置`：负数加 `2ᵏ − 1`（让算术右移向零取整）。
    fn sdiv_bias(&mut self, x: R, k: i32) -> R {
        let s = if k == 1 { x } else { self.ri(IOp::Srai, x, 31) };
        let t = self.ri(IOp::Srli, s, 32 - k);
        self.rr(IOp::Add, x, t)
    }

    /// `x − q · d`。
    fn remainder(&mut self, x: R, q: R, d: i32) -> R {
        let qd = match d.cast_unsigned() {
            d if d.is_power_of_two() => self.ri(IOp::Slli, q, d.trailing_zeros().cast_signed()),
            _ => {
                let k = self.li(d);
                self.rr(Zmmul::Mul, q, k)
            }
        };
        self.rr(IOp::Sub, x, qd)
    }

    /// ⭐ `op x, d`（`d` 常数，`x` 是 `w` 位：无符号的已零扩展、有符号的已符号扩展）⇒ 不用除法的序列；不划算 / 不认 ⇒ `None`。
    pub(super) fn div_by_const(&mut self, op: BinOp, x: R, d: i32, w: u32) -> Option<R> {
        match op {
            BinOp::UDiv => {
                let d = if w < 32 { d.cast_unsigned() & ((1 << w) - 1) } else { d.cast_unsigned() };
                self.udiv_const(x, d, 32 - w)
            }
            BinOp::URem => {
                let d = if w < 32 { d.cast_unsigned() & ((1 << w) - 1) } else { d.cast_unsigned() };
                if d.is_power_of_two() {
                    let m = (d - 1).cast_signed();
                    return Some(if (-2048..2048).contains(&m) { self.ri(IOp::Andi, x, m) } else {
                        let k = self.li(m);
                        self.rr(IOp::And, x, k)
                    });
                }
                if !self.has(&Zmmul::Mul) {
                    return None;
                }
                let q = self.udiv_const(x, d, 32 - w)?;
                Some(self.remainder(x, q, d.cast_signed()))
            }
            BinOp::SDiv => self.sdiv_const(x, d),
            BinOp::SRem => match d {
                0 | i32::MIN => None,
                1 | -1 => Some(R::ZERO),
                d if d.unsigned_abs().is_power_of_two() => {
                    let k = d.unsigned_abs().trailing_zeros().cast_signed();
                    let biased = self.sdiv_bias(x, k);
                    let m = -(1i32 << k);
                    let t = if (-2048..2048).contains(&m) { self.ri(IOp::Andi, biased, m) } else {
                        let km = self.li(m);
                        self.rr(IOp::And, biased, km)
                    };
                    Some(self.rr(IOp::Sub, x, t))
                }
                _ if !self.has(&Zmmul::Mul) => None,
                d => {
                    let q = self.sdiv_const(x, d)?;
                    Some(self.remainder(x, q, d))
                }
            },
            _ => None,
        }
    }

    /// ⭐ i64（`x` 两个字）的 `udiv` / `urem` 除以常数 `d`（同 LLVM `expandUDIVREMByConstantViaUREMDecomposition`）；
    /// 不合条件 ⇒ `None`（调库）。
    pub(super) fn wide_udivrem_const(&mut self, op: BinOp, x: &[R], d: u64) -> Option<Vec<R>> {
        if d <= 1 || x.len() != 2 || !self.has(&Zmmul::Mulhu) || !self.has(&Zmmul::Mul) || !matches!(op, BinOp::UDiv | BinOp::URem) {
            return None;
        }
        // 偶数除数先移掉 2 的幂；剩下的要小于 2³²
        let tz = d.trailing_zeros();
        let dd = d >> tz;
        if dd >= 1 << 32 {
            return None;
        }
        // 最大的块宽 W（> 16，跳过 31：不够放进位）使 2ᵂ mod dd = 1；其次 2ᵂ mod dd = dd − 1（交替加减，W ≠ 32）
        let (mut best, mut alt) = (0, 0);
        for w in (17..=32u32).rev() {
            if w == 31 {
                continue;
            }
            let m = (1u64 << w) % dd;
            if m == 1 {
                best = w;
                break;
            }
            if w != 32 && m == dd - 1 {
                alt = w;
            }
        }
        let alternate = best == 0;
        if alternate {
            if alt == 0 {
                return None;
            }
            best = alt;
        }
        let (mut ll, mut lh) = (x[0], x[1]);
        // 移出去的低位是余数的一部分
        let (mut part_l, mut part_h) = (R::ZERO, R::ZERO);
        if tz > 0 && op != BinOp::UDiv {
            match tz {
                t if t < 32 => part_l = self.and_mask(ll, t),
                32 => part_l = ll,
                t => {
                    part_l = ll;
                    part_h = self.and_mask(lh, t - 32);
                }
            }
        }
        let sum = if best == 32 {
            (ll, lh) = self.shr_pair(ll, lh, tz);
            let s = self.rr(IOp::Add, ll, lh);
            let c = self.rr(IOp::Sltu, s, ll);
            self.rr(IOp::Add, s, c)
        } else {
            let mut sum = R::ZERO;
            let mut i = 0;
            while i < 64 - tz {
                let shift = i + tz;
                let mut chunk = match shift {
                    0 => ll,
                    s if s >= 32 => self.imm0(IOp::Srli, lh, (s - 32).cast_signed()),
                    s => self.fshr(ll, lh, s),
                };
                if i + best < 64 - tz {
                    chunk = self.and_mask(chunk, best);
                }
                sum = if sum == R::ZERO && i == 0 {
                    chunk
                } else if alternate && (i / best) % 2 == 1 {
                    self.rr(IOp::Sub, sum, chunk)
                } else {
                    self.rr(IOp::Add, sum, chunk)
                };
                i += best;
            }
            if alternate {
                // 和可能是负的：加 (2ᵂ + 1)（dd 的倍数），4 块时加两倍
                let chunks = (64 - tz).div_ceil(best);
                let mut adjust = (1u32 << best) | 1;
                if chunks == 4 {
                    adjust <<= 1;
                }
                let k = self.li(adjust.cast_signed());
                sum = self.rr(IOp::Add, sum, k);
            }
            sum
        };
        let rem_l = self.div_by_const(BinOp::URem, sum, (dd as u32).cast_signed(), 32)?;
        if op == BinOp::UDiv {
            if best != 32 {
                (ll, lh) = self.shr_pair(ll, lh, tz);
            }
            let dividend = self.wide_sub(&[ll, lh], &[rem_l, R::ZERO]);
            // dd 是奇数：模 2⁶⁴ 的乘法逆元（牛顿迭代，每轮正确位数翻倍）
            let mut inv = dd;
            for _ in 0..5 {
                inv = inv.wrapping_mul(2u64.wrapping_sub(dd.wrapping_mul(inv)));
            }
            let k = [self.li(inv as u32 as i32), self.li((inv >> 32) as u32 as i32)];
            return self.wide_mul(&dividend, &k).ok();
        }
        // 余数左移回去、拼上移出去的低位
        let (rem_l, rem_h) = match tz {
            0 => (rem_l, R::ZERO),
            t if t < 32 => {
                let h = self.ri(IOp::Srli, rem_l, (32 - t).cast_signed());
                let l = self.ri(IOp::Slli, rem_l, t.cast_signed());
                (self.rr(IOp::Or, l, part_l), h)
            }
            32 => (part_l, rem_l),
            t => {
                let h = self.ri(IOp::Slli, rem_l, (t - 32).cast_signed());
                (part_l, self.rr(IOp::Or, h, part_h))
            }
        };
        Some(vec![rem_l, rem_h])
    }

    /// `x` 的低 `k` 位（1 ≤ k < 32）。
    fn and_mask(&mut self, x: R, k: u32) -> R {
        let m = ((1u64 << k) - 1) as u32 as i32;
        if (-2048..2048).contains(&m) {
            self.ri(IOp::Andi, x, m)
        } else {
            let km = self.li(m);
            self.rr(IOp::And, x, km)
        }
    }

    /// `hi:lo` 右移 `s` 位（0 < s < 32）后的低字。
    fn fshr(&mut self, lo: R, hi: R, s: u32) -> R {
        let l = self.ri(IOp::Srli, lo, s.cast_signed());
        let h = self.ri(IOp::Slli, hi, (32 - s).cast_signed());
        self.rr(IOp::Or, l, h)
    }

    /// `hi:lo` 逻辑右移 `s` 位（0 ≤ s < 64）。
    fn shr_pair(&mut self, lo: R, hi: R, s: u32) -> (R, R) {
        match s {
            0 => (lo, hi),
            s if s < 32 => (self.fshr(lo, hi, s), self.ri(IOp::Srli, hi, s.cast_signed())),
            32 => (hi, R::ZERO),
            s => (self.ri(IOp::Srli, hi, (s - 32).cast_signed()), R::ZERO),
        }
    }
}
