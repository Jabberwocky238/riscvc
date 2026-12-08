//! `xtheadba`：`th.addsl`。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadBa`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, UImm, mlir};

use super::{Visit, XtExec, XtTable, n, x};
use crate::ext::Exec;

/// `th.addsl`
#[mlir::op(
    "xtheadba.th_addsl",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.addsl` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00000 imm:2 rs2:5 rs1:5 001 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThAddsl {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThAddsl {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        c.set(n(self.rd), c.x(x(ssa, self.rs1)).wrapping_add(c.x(x(ssa, self.rs2)) << self.imm.0));
    }
}

/// `xtheadba` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadBa;

impl XtTable for XTheadBa {
    const NAME: &str = "xtheadba";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThAddsl>();
    }
}
