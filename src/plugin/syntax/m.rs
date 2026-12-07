//! `m` 方言的语法：内置扩展 [`M`](crate::feature::M) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("m")]
struct MDialect;

impl Syntax for crate::feature::M {
    fn register(dialects: &mut Dialects) {
        let mut d = MDialect::default();
        d.register_op::<DivOp>();
        d.register_op::<DivuOp>();
        d.register_op::<RemOp>();
        d.register_op::<RemuOp>();
        dialects.add(d);
    }
}

/// `div`
#[mlir::op(
    "m.div",
    generic_only
)]
struct DivOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `divu`
#[mlir::op(
    "m.divu",
    generic_only
)]
struct DivuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `rem`
#[mlir::op(
    "m.rem",
    generic_only
)]
struct RemOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `remu`
#[mlir::op(
    "m.remu",
    generic_only
)]
struct RemuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
