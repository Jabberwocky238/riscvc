//! `xtheadmac`：`th.mula` / `th.muls` / `th.mulah` / `th.mulsh`（累加：rd 也是 operand，与结果同一个寄存器）。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadMac`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, mlir};

use super::{Visit, XtExec, XtTable, n, x};
use crate::ext::Exec;

/// `th.mula`
#[mlir::op(
    "xtheadmac.th_mula",
    format = "$acc `,` $rs1 `,` $rs2 attr-dict `:` type($acc) `,` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.mula` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010000 rs2:5 rs1:5 001 {rd, acc}:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThMula {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// rd 的旧值（与结果同一个寄存器）
    #[dtype(reg = Gpr)]
    pub acc: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
}

impl XtExec for ThMula {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(n(self.rd)).wrapping_add(c.x(x(ssa, self.rs1)).wrapping_mul(c.x(x(ssa, self.rs2)))));
    }
}

/// `th.muls`
#[mlir::op(
    "xtheadmac.th_muls",
    format = "$acc `,` $rs1 `,` $rs2 attr-dict `:` type($acc) `,` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.muls` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010001 rs2:5 rs1:5 001 {rd, acc}:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThMuls {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// rd 的旧值（与结果同一个寄存器）
    #[dtype(reg = Gpr)]
    pub acc: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
}

impl XtExec for ThMuls {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(n(self.rd)).wrapping_sub(c.x(x(ssa, self.rs1)).wrapping_mul(c.x(x(ssa, self.rs2)))));
    }
}

/// `th.mulah`
#[mlir::op(
    "xtheadmac.th_mulah",
    format = "$acc `,` $rs1 `,` $rs2 attr-dict `:` type($acc) `,` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.mulah` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010100 rs2:5 rs1:5 001 {rd, acc}:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThMulah {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// rd 的旧值（与结果同一个寄存器）
    #[dtype(reg = Gpr)]
    pub acc: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
}

impl XtExec for ThMulah {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(n(self.rd)).wrapping_add(h(c.x(x(ssa, self.rs1)), c.x(x(ssa, self.rs2)))));
    }
}

/// `th.mulsh`
#[mlir::op(
    "xtheadmac.th_mulsh",
    format = "$acc `,` $rs1 `,` $rs2 attr-dict `:` type($acc) `,` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.mulsh` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010101 rs2:5 rs1:5 001 {rd, acc}:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThMulsh {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// rd 的旧值（与结果同一个寄存器）
    #[dtype(reg = Gpr)]
    pub acc: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
}

impl XtExec for ThMulsh {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(n(self.rd)).wrapping_sub(h(c.x(x(ssa, self.rs1)), c.x(x(ssa, self.rs2)))));
    }
}

/// `xtheadmac` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadMac;

impl XtTable for XTheadMac {
    const NAME: &str = "xtheadmac";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThMula>()
            || v.op::<ThMuls>()
            || v.op::<ThMulah>()
            || v.op::<ThMulsh>();
    }
}

/// 低 16 位按有符号相乘
fn h(a: u32, b: u32) -> u32 {
    (i32::from(a as u16 as i16) * i32::from(b as u16 as i16)).cast_unsigned()
}
