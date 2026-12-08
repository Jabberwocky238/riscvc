//! `xtheadbb` 方言的语法：内置扩展 [`XTheadBb`](crate::feature::xthead::bb::XTheadBb) 的每条指令一个高层 op（只有通用形式，选指令前的 SSA 值）；同一方言里还注册了它的机器级 op（见 `feature/xthead`）。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadbb")]
struct XtheadbbDialect;

impl Syntax for crate::feature::xthead::bb::XTheadBb {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadbbDialect::default();
        d.register_op::<ThSrriOp>();
        d.register_op::<ThExtOp>();
        d.register_op::<ThExtuOp>();
        d.register_op::<ThFf0Op>();
        d.register_op::<ThFf1Op>();
        d.register_op::<ThRevOp>();
        d.register_op::<ThTstnbzOp>();
        <crate::feature::xthead::bb::XTheadBb as crate::feature::xthead::XtTable>::register_ops(&mut d);
        dialects.add(d);
    }
}

/// `th.srri`
#[mlir::op(
    "xtheadbb.th.srri",
    generic_only
)]
struct ThSrriOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.ext`
#[mlir::op(
    "xtheadbb.th.ext",
    generic_only
)]
struct ThExtOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.extu`
#[mlir::op(
    "xtheadbb.th.extu",
    generic_only
)]
struct ThExtuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.ff0`
#[mlir::op(
    "xtheadbb.th.ff0",
    generic_only
)]
struct ThFf0Op {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.ff1`
#[mlir::op(
    "xtheadbb.th.ff1",
    generic_only
)]
struct ThFf1Op {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.rev`
#[mlir::op(
    "xtheadbb.th.rev",
    generic_only
)]
struct ThRevOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.tstnbz`
#[mlir::op(
    "xtheadbb.th.tstnbz",
    generic_only
)]
struct ThTstnbzOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
