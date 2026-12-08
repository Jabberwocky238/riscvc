//! `xtheadbb`：`th.srri`、`th.ext(u)`、`th.ff0` / `th.ff1`、`th.rev`、`th.tstnbz`。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadBb`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, UImm, mlir};

use super::{Visit, XtExec, XtTable, n, x};
use crate::ext::Exec;

/// `th.srri`
#[mlir::op(
    "xtheadbb.th_srri",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.srri` $rd `,` $rs1 `,` $shamt",
    mcfmt = "0001000 shamt:5 rs1:5 001 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSrri {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 移位量 / 位号
    pub shamt: UImm<5>,
}

impl XtExec for ThSrri {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(x(ssa, self.rs1)).rotate_right(self.shamt.0));
    }
}

/// `th.ext`
#[mlir::op(
    "xtheadbb.th_ext",
    format = "$rs1 `,` $msb `,` $lsb attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.ext` $rd `,` $rs1 `,` $msb `,` $lsb",
    mcfmt = "0 msb:5 0 lsb:5 rs1:5 010 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThExt {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 最高位
    pub msb: UImm<5>,
    /// 最低位
    pub lsb: UImm<5>,
}

impl XtExec for ThExt {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), bits(c.x(x(ssa, self.rs1)), self.msb.0, self.lsb.0, true));
    }
}

/// `th.extu`
#[mlir::op(
    "xtheadbb.th_extu",
    format = "$rs1 `,` $msb `,` $lsb attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.extu` $rd `,` $rs1 `,` $msb `,` $lsb",
    mcfmt = "0 msb:5 0 lsb:5 rs1:5 011 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThExtu {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 最高位
    pub msb: UImm<5>,
    /// 最低位
    pub lsb: UImm<5>,
}

impl XtExec for ThExtu {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), bits(c.x(x(ssa, self.rs1)), self.msb.0, self.lsb.0, false));
    }
}

/// `th.ff0`
#[mlir::op(
    "xtheadbb.th_ff0",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.ff0` $rd `,` $rs1",
    mcfmt = "100001000000 rs1:5 001 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThFf0 {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThFf0 {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(x(ssa, self.rs1)).leading_ones());
    }
}

/// `th.ff1`
#[mlir::op(
    "xtheadbb.th_ff1",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.ff1` $rd `,` $rs1",
    mcfmt = "100001100000 rs1:5 001 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThFf1 {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThFf1 {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(x(ssa, self.rs1)).leading_zeros());
    }
}

/// `th.rev`
#[mlir::op(
    "xtheadbb.th_rev",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.rev` $rd `,` $rs1",
    mcfmt = "100000100000 rs1:5 001 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThRev {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThRev {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(x(ssa, self.rs1)).swap_bytes());
    }
}

/// `th.tstnbz`
#[mlir::op(
    "xtheadbb.th_tstnbz",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.tstnbz` $rd `,` $rs1",
    mcfmt = "100000000000 rs1:5 001 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThTstnbz {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThTstnbz {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), u32::from_le_bytes(c.x(x(ssa, self.rs1)).to_le_bytes().map(|b| if b == 0 { 0xff } else { 0 })));
    }
}

/// `xtheadbb` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadBb;

impl XtTable for XTheadBb {
    const NAME: &str = "xtheadbb";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThSrri>()
            || v.op::<ThExt>()
            || v.op::<ThExtu>()
            || v.op::<ThFf0>()
            || v.op::<ThFf1>()
            || v.op::<ThRev>()
            || v.op::<ThTstnbz>();
    }
}

/// `v` 的第 `msb`–`lsb` 位（`msb` 小于 `lsb` 时按 `lsb` 算），`signed` 时符号扩展
fn bits(v: u32, msb: u32, lsb: u32, signed: bool) -> u32 {
    let msb = msb.max(lsb);
    let width = msb - lsb + 1;
    let t = v << (31 - msb);
    if signed { (t.cast_signed() >> (32 - width)).cast_unsigned() } else { t >> (32 - width) }
}
