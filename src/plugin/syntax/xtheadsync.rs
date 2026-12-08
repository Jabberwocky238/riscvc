//! `xtheadsync` 方言的语法：内置扩展 [`XTheadSync`](crate::feature::xthead::sync::XTheadSync) 的每条指令一个高层 op（只有通用形式，选指令前的 SSA 值）；同一方言里还注册了它的机器级 op（见 `feature/xthead`）。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadsync")]
struct XtheadsyncDialect;

impl Syntax for crate::feature::xthead::sync::XTheadSync {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadsyncDialect::default();
        d.register_op::<ThSfenceVmasOp>();
        d.register_op::<ThSyncOp>();
        d.register_op::<ThSyncSOp>();
        d.register_op::<ThSyncIOp>();
        d.register_op::<ThSyncIsOp>();
        <crate::feature::xthead::sync::XTheadSync as crate::feature::xthead::XtTable>::register_ops(&mut d);
        dialects.add(d);
    }
}

/// `th.sfence.vmas`
#[mlir::op(
    "xtheadsync.th.sfence.vmas",
    generic_only
)]
struct ThSfenceVmasOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.sync`
#[mlir::op(
    "xtheadsync.th.sync",
    generic_only
)]
struct ThSyncOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.sync.s`
#[mlir::op(
    "xtheadsync.th.sync.s",
    generic_only
)]
struct ThSyncSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.sync.i`
#[mlir::op(
    "xtheadsync.th.sync.i",
    generic_only
)]
struct ThSyncIOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.sync.is`
#[mlir::op(
    "xtheadsync.th.sync.is",
    generic_only
)]
struct ThSyncIsOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
