//! `xtheadbs` 方言的语法：内置扩展 [`XTheadBs`](crate::feature::xthead::bs::XTheadBs) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadbs")]
struct XtheadbsDialect;

impl Syntax for crate::feature::xthead::bs::XTheadBs {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadbsDialect::default();
        d.register_op::<ThTstOp>();
        dialects.add(d);
    }
}

/// `th.tst`
#[mlir::op(
    "xtheadbs.th.tst",
    generic_only
)]
struct ThTstOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
