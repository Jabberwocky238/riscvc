//! `zmmul` 方言的语法：内置扩展 [`Zmmul`](crate::feature::Zmmul) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("zmmul")]
struct ZmmulDialect;

impl Syntax for crate::feature::Zmmul {
    fn register(dialects: &mut Dialects) {
        let mut d = ZmmulDialect::default();
        d.register_op::<MulOp>();
        d.register_op::<MulhOp>();
        d.register_op::<MulhsuOp>();
        d.register_op::<MulhuOp>();
        dialects.add(d);
    }
}

/// `mul`
#[mlir::op(
    "zmmul.mul",
    generic_only
)]
struct MulOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `mulh`
#[mlir::op(
    "zmmul.mulh",
    generic_only
)]
struct MulhOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `mulhsu`
#[mlir::op(
    "zmmul.mulhsu",
    generic_only
)]
struct MulhsuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `mulhu`
#[mlir::op(
    "zmmul.mulhu",
    generic_only
)]
struct MulhuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
