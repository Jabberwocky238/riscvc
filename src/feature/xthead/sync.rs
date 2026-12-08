//! `xtheadsync`：同步与 TLB（解释器里都是空操作）。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadSync`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, mlir};

use super::{Visit, XtExec, XtTable};
use crate::ext::Exec;

/// `th.sfence.vmas`
#[mlir::op(
    "xtheadsync.th_sfence_vmas",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2)",
    asmfmt = "`th.sfence.vmas` $rs1 `,` $rs2",
    mcfmt = "0000010 rs2:5 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThSfenceVmas {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
}

impl XtExec for ThSfenceVmas {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.sync`
#[mlir::op(
    "xtheadsync.th_sync",
    format = "attr-dict",
    asmfmt = "`th.sync`",
    mcfmt = "00000001100000000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThSync {
}

impl XtExec for ThSync {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.sync.s`
#[mlir::op(
    "xtheadsync.th_sync_s",
    format = "attr-dict",
    asmfmt = "`th.sync.s`",
    mcfmt = "00000001100100000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThSyncS {
}

impl XtExec for ThSyncS {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.sync.i`
#[mlir::op(
    "xtheadsync.th_sync_i",
    format = "attr-dict",
    asmfmt = "`th.sync.i`",
    mcfmt = "00000001101000000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThSyncI {
}

impl XtExec for ThSyncI {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.sync.is`
#[mlir::op(
    "xtheadsync.th_sync_is",
    format = "attr-dict",
    asmfmt = "`th.sync.is`",
    mcfmt = "00000001101100000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThSyncIs {
}

impl XtExec for ThSyncIs {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `xtheadsync` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadSync;

impl XtTable for XTheadSync {
    const NAME: &str = "xtheadsync";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThSfenceVmas>()
            || v.op::<ThSync>()
            || v.op::<ThSyncS>()
            || v.op::<ThSyncI>()
            || v.op::<ThSyncIs>();
    }
}
