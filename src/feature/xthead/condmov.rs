//! `xtheadcondmov`：`th.mveqz` / `th.mvnez`（不搬时 rd 不变：rd 也是 operand，与结果同一个寄存器）。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadCondMov`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, mlir};

use super::{Visit, XtExec, XtTable, n, x};
use crate::ext::Exec;

/// `th.mveqz`
#[mlir::op(
    "xtheadcondmov.th_mveqz",
    format = "$acc `,` $rs1 `,` $rs2 attr-dict `:` type($acc) `,` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.mveqz` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0100000 rs2:5 rs1:5 001 {rd, acc}:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThMveqz {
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

impl XtExec for ThMveqz {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        if c.x(x(ssa, self.rs2)) == 0 {
            c.set(n(self.rd), c.x(x(ssa, self.rs1)));
        }
    }
}

/// `th.mvnez`
#[mlir::op(
    "xtheadcondmov.th_mvnez",
    format = "$acc `,` $rs1 `,` $rs2 attr-dict `:` type($acc) `,` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.mvnez` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0100001 rs2:5 rs1:5 001 {rd, acc}:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThMvnez {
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

impl XtExec for ThMvnez {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        if c.x(x(ssa, self.rs2)) != 0 {
            c.set(n(self.rd), c.x(x(ssa, self.rs1)));
        }
    }
}

/// `xtheadcondmov` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadCondMov;

impl XtTable for XTheadCondMov {
    const NAME: &str = "xtheadcondmov";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThMveqz>()
            || v.op::<ThMvnez>();
    }
}
