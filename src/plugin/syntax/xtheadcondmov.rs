//! `xtheadcondmov` 方言的语法：内置扩展 [`XTheadCondMov`](crate::feature::xthead::condmov::XTheadCondMov) 的每条指令一个高层 op（只有通用形式，选指令前的 SSA 值）；同一方言里还注册了它的机器级 op（见 `feature/xthead`）。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadcondmov")]
struct XtheadcondmovDialect;

impl Syntax for crate::feature::xthead::condmov::XTheadCondMov {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadcondmovDialect::default();
        d.register_op::<ThMveqzOp>();
        d.register_op::<ThMvnezOp>();
        <crate::feature::xthead::condmov::XTheadCondMov as crate::feature::xthead::XtTable>::register_ops(&mut d);
        dialects.add(d);
    }
}

/// `th.mveqz`
#[mlir::op(
    "xtheadcondmov.th.mveqz",
    generic_only
)]
struct ThMveqzOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.mvnez`
#[mlir::op(
    "xtheadcondmov.th.mvnez",
    generic_only
)]
struct ThMvnezOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
