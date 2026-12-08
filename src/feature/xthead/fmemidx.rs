//! `xtheadfmemidx`：`th.flrw` / `th.fsrw`（要 F）。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadFMemIdx`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::{Gpr, Fpr};
use mliruno::format::{SsaCfg, UImm, mlir};

use super::{Visit, XtExec, XtTable, f, fv, x};
use crate::ext::Exec;

/// `th.flrw`
#[mlir::op(
    "xtheadfmemidx.th_flrw",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.flrw` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "01000 imm:2 rs2:5 rs1:5 110 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThFlrw {
    /// 结果 rd
    #[dtype]
    pub rd: Fpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThFlrw {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        let v = c.load(c.x(x(ssa, self.rs1)).wrapping_add(c.x(x(ssa, self.rs2)) << self.imm.0), 4);
        c.fset_bits(f(self.rd), v);
    }
}

/// `th.fsrw`
#[mlir::op(
    "xtheadfmemidx.th_fsrw",
    format = "$data `,` $rs1 `,` $rs2 `,` $imm attr-dict `:` type($data) `,` type($rs1) `,` type($rs2)",
    asmfmt = "`th.fsrw` $data `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "01000 imm:2 rs2:5 rs1:5 111 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThFsrw {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Fpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThFsrw {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        let v = c.f(fv(ssa, self.data));
        c.store(c.x(x(ssa, self.rs1)).wrapping_add(c.x(x(ssa, self.rs2)) << self.imm.0), &v.to_le_bytes());
    }
}

/// `xtheadfmemidx` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadFMemIdx;

impl XtTable for XTheadFMemIdx {
    const NAME: &str = "xtheadfmemidx";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThFlrw>()
            || v.op::<ThFsrw>();
    }
}
