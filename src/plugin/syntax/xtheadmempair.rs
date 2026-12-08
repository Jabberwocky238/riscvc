//! `xtheadmempair` 方言的语法：内置扩展 [`XTheadMemPair`](crate::feature::xthead::mempair::XTheadMemPair) 的每条指令一个高层 op（只有通用形式，选指令前的 SSA 值）；同一方言里还注册了它的机器级 op（见 `feature/xthead`）。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadmempair")]
struct XtheadmempairDialect;

impl Syntax for crate::feature::xthead::mempair::XTheadMemPair {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadmempairDialect::default();
        d.register_op::<ThLwdOp>();
        d.register_op::<ThLwudOp>();
        d.register_op::<ThSwdOp>();
        <crate::feature::xthead::mempair::XTheadMemPair as crate::feature::xthead::XtTable>::register_ops(&mut d);
        dialects.add(d);
    }
}

/// `th.lwd`
#[mlir::op(
    "xtheadmempair.th.lwd",
    generic_only
)]
struct ThLwdOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lwud`
#[mlir::op(
    "xtheadmempair.th.lwud",
    generic_only
)]
struct ThLwudOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.swd`
#[mlir::op(
    "xtheadmempair.th.swd",
    generic_only
)]
struct ThSwdOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
