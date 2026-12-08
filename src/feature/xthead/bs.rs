//! `xtheadbs`：`th.tst`。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadBs`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, UImm, mlir};

use super::{Visit, XtExec, XtTable, n, x};
use crate::ext::Exec;

/// `th.tst`
#[mlir::op(
    "xtheadbs.th_tst",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`th.tst` $rd `,` $rs1 `,` $shamt",
    mcfmt = "1000100 shamt:5 rs1:5 001 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThTst {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 移位量 / 位号
    pub shamt: UImm<5>,
}

impl XtExec for ThTst {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), (c.x(x(ssa, self.rs1)) >> self.shamt.0) & 1);
    }
}

/// `xtheadbs` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadBs;

impl XtTable for XTheadBs {
    const NAME: &str = "xtheadbs";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThTst>();
    }
}
