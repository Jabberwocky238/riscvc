//! `xtheadmemidx` 方言的语法：内置扩展 [`XTheadMemIdx`](crate::feature::xthead::memidx::XTheadMemIdx) 的每条指令一个高层 op（只有通用形式，选指令前的 SSA 值）；同一方言里还注册了它的机器级 op（见 `feature/xthead`）。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadmemidx")]
struct XtheadmemidxDialect;

impl Syntax for crate::feature::xthead::memidx::XTheadMemIdx {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadmemidxDialect::default();
        d.register_op::<ThLbiaOp>();
        d.register_op::<ThLbibOp>();
        d.register_op::<ThLbuiaOp>();
        d.register_op::<ThLbuibOp>();
        d.register_op::<ThLhiaOp>();
        d.register_op::<ThLhibOp>();
        d.register_op::<ThLhuiaOp>();
        d.register_op::<ThLhuibOp>();
        d.register_op::<ThLwiaOp>();
        d.register_op::<ThLwibOp>();
        d.register_op::<ThSbiaOp>();
        d.register_op::<ThSbibOp>();
        d.register_op::<ThShiaOp>();
        d.register_op::<ThShibOp>();
        d.register_op::<ThSwiaOp>();
        d.register_op::<ThSwibOp>();
        d.register_op::<ThLrbOp>();
        d.register_op::<ThLrbuOp>();
        d.register_op::<ThLurbOp>();
        d.register_op::<ThLurbuOp>();
        d.register_op::<ThLrhOp>();
        d.register_op::<ThLrhuOp>();
        d.register_op::<ThLurhOp>();
        d.register_op::<ThLurhuOp>();
        d.register_op::<ThLrwOp>();
        d.register_op::<ThLurwOp>();
        d.register_op::<ThSrbOp>();
        d.register_op::<ThSurbOp>();
        d.register_op::<ThSrhOp>();
        d.register_op::<ThSurhOp>();
        d.register_op::<ThSrwOp>();
        d.register_op::<ThSurwOp>();
        <crate::feature::xthead::memidx::XTheadMemIdx as crate::feature::xthead::XtTable>::register_ops(&mut d);
        dialects.add(d);
    }
}

/// `th.lbia`
#[mlir::op(
    "xtheadmemidx.th.lbia",
    generic_only
)]
struct ThLbiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lbib`
#[mlir::op(
    "xtheadmemidx.th.lbib",
    generic_only
)]
struct ThLbibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lbuia`
#[mlir::op(
    "xtheadmemidx.th.lbuia",
    generic_only
)]
struct ThLbuiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lbuib`
#[mlir::op(
    "xtheadmemidx.th.lbuib",
    generic_only
)]
struct ThLbuibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lhia`
#[mlir::op(
    "xtheadmemidx.th.lhia",
    generic_only
)]
struct ThLhiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lhib`
#[mlir::op(
    "xtheadmemidx.th.lhib",
    generic_only
)]
struct ThLhibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lhuia`
#[mlir::op(
    "xtheadmemidx.th.lhuia",
    generic_only
)]
struct ThLhuiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lhuib`
#[mlir::op(
    "xtheadmemidx.th.lhuib",
    generic_only
)]
struct ThLhuibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lwia`
#[mlir::op(
    "xtheadmemidx.th.lwia",
    generic_only
)]
struct ThLwiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lwib`
#[mlir::op(
    "xtheadmemidx.th.lwib",
    generic_only
)]
struct ThLwibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.sbia`
#[mlir::op(
    "xtheadmemidx.th.sbia",
    generic_only
)]
struct ThSbiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.sbib`
#[mlir::op(
    "xtheadmemidx.th.sbib",
    generic_only
)]
struct ThSbibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.shia`
#[mlir::op(
    "xtheadmemidx.th.shia",
    generic_only
)]
struct ThShiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.shib`
#[mlir::op(
    "xtheadmemidx.th.shib",
    generic_only
)]
struct ThShibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.swia`
#[mlir::op(
    "xtheadmemidx.th.swia",
    generic_only
)]
struct ThSwiaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.swib`
#[mlir::op(
    "xtheadmemidx.th.swib",
    generic_only
)]
struct ThSwibOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lrb`
#[mlir::op(
    "xtheadmemidx.th.lrb",
    generic_only
)]
struct ThLrbOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lrbu`
#[mlir::op(
    "xtheadmemidx.th.lrbu",
    generic_only
)]
struct ThLrbuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lurb`
#[mlir::op(
    "xtheadmemidx.th.lurb",
    generic_only
)]
struct ThLurbOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lurbu`
#[mlir::op(
    "xtheadmemidx.th.lurbu",
    generic_only
)]
struct ThLurbuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lrh`
#[mlir::op(
    "xtheadmemidx.th.lrh",
    generic_only
)]
struct ThLrhOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lrhu`
#[mlir::op(
    "xtheadmemidx.th.lrhu",
    generic_only
)]
struct ThLrhuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lurh`
#[mlir::op(
    "xtheadmemidx.th.lurh",
    generic_only
)]
struct ThLurhOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lurhu`
#[mlir::op(
    "xtheadmemidx.th.lurhu",
    generic_only
)]
struct ThLurhuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lrw`
#[mlir::op(
    "xtheadmemidx.th.lrw",
    generic_only
)]
struct ThLrwOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.lurw`
#[mlir::op(
    "xtheadmemidx.th.lurw",
    generic_only
)]
struct ThLurwOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.srb`
#[mlir::op(
    "xtheadmemidx.th.srb",
    generic_only
)]
struct ThSrbOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.surb`
#[mlir::op(
    "xtheadmemidx.th.surb",
    generic_only
)]
struct ThSurbOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.srh`
#[mlir::op(
    "xtheadmemidx.th.srh",
    generic_only
)]
struct ThSrhOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.surh`
#[mlir::op(
    "xtheadmemidx.th.surh",
    generic_only
)]
struct ThSurhOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.srw`
#[mlir::op(
    "xtheadmemidx.th.srw",
    generic_only
)]
struct ThSrwOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.surw`
#[mlir::op(
    "xtheadmemidx.th.surw",
    generic_only
)]
struct ThSurwOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
