//! `a` 方言的语法：内置扩展 [`Atomic`](crate::feature::Atomic) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("a")]
struct ADialect;

impl Syntax for crate::feature::Atomic {
    fn register(dialects: &mut Dialects) {
        let mut d = ADialect::default();
        d.register_op::<LrWOp>();
        d.register_op::<LrWAqOp>();
        d.register_op::<LrWRlOp>();
        d.register_op::<LrWAqrlOp>();
        d.register_op::<ScWOp>();
        d.register_op::<ScWAqOp>();
        d.register_op::<ScWRlOp>();
        d.register_op::<ScWAqrlOp>();
        d.register_op::<AmoswapWOp>();
        d.register_op::<AmoswapWAqOp>();
        d.register_op::<AmoswapWRlOp>();
        d.register_op::<AmoswapWAqrlOp>();
        d.register_op::<AmoaddWOp>();
        d.register_op::<AmoaddWAqOp>();
        d.register_op::<AmoaddWRlOp>();
        d.register_op::<AmoaddWAqrlOp>();
        d.register_op::<AmoxorWOp>();
        d.register_op::<AmoxorWAqOp>();
        d.register_op::<AmoxorWRlOp>();
        d.register_op::<AmoxorWAqrlOp>();
        d.register_op::<AmoandWOp>();
        d.register_op::<AmoandWAqOp>();
        d.register_op::<AmoandWRlOp>();
        d.register_op::<AmoandWAqrlOp>();
        d.register_op::<AmoorWOp>();
        d.register_op::<AmoorWAqOp>();
        d.register_op::<AmoorWRlOp>();
        d.register_op::<AmoorWAqrlOp>();
        d.register_op::<AmominWOp>();
        d.register_op::<AmominWAqOp>();
        d.register_op::<AmominWRlOp>();
        d.register_op::<AmominWAqrlOp>();
        d.register_op::<AmomaxWOp>();
        d.register_op::<AmomaxWAqOp>();
        d.register_op::<AmomaxWRlOp>();
        d.register_op::<AmomaxWAqrlOp>();
        d.register_op::<AmominuWOp>();
        d.register_op::<AmominuWAqOp>();
        d.register_op::<AmominuWRlOp>();
        d.register_op::<AmominuWAqrlOp>();
        d.register_op::<AmomaxuWOp>();
        d.register_op::<AmomaxuWAqOp>();
        d.register_op::<AmomaxuWRlOp>();
        d.register_op::<AmomaxuWAqrlOp>();
        dialects.add(d);
    }
}

/// `lr.w`
#[mlir::op(
    "a.lr.w",
    generic_only
)]
struct LrWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `lr.w.aq`
#[mlir::op(
    "a.lr.w.aq",
    generic_only
)]
struct LrWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `lr.w.rl`
#[mlir::op(
    "a.lr.w.rl",
    generic_only
)]
struct LrWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `lr.w.aqrl`
#[mlir::op(
    "a.lr.w.aqrl",
    generic_only
)]
struct LrWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `sc.w`
#[mlir::op(
    "a.sc.w",
    generic_only
)]
struct ScWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `sc.w.aq`
#[mlir::op(
    "a.sc.w.aq",
    generic_only
)]
struct ScWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `sc.w.rl`
#[mlir::op(
    "a.sc.w.rl",
    generic_only
)]
struct ScWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `sc.w.aqrl`
#[mlir::op(
    "a.sc.w.aqrl",
    generic_only
)]
struct ScWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoswap.w`
#[mlir::op(
    "a.amoswap.w",
    generic_only
)]
struct AmoswapWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoswap.w.aq`
#[mlir::op(
    "a.amoswap.w.aq",
    generic_only
)]
struct AmoswapWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoswap.w.rl`
#[mlir::op(
    "a.amoswap.w.rl",
    generic_only
)]
struct AmoswapWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoswap.w.aqrl`
#[mlir::op(
    "a.amoswap.w.aqrl",
    generic_only
)]
struct AmoswapWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoadd.w`
#[mlir::op(
    "a.amoadd.w",
    generic_only
)]
struct AmoaddWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoadd.w.aq`
#[mlir::op(
    "a.amoadd.w.aq",
    generic_only
)]
struct AmoaddWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoadd.w.rl`
#[mlir::op(
    "a.amoadd.w.rl",
    generic_only
)]
struct AmoaddWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoadd.w.aqrl`
#[mlir::op(
    "a.amoadd.w.aqrl",
    generic_only
)]
struct AmoaddWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoxor.w`
#[mlir::op(
    "a.amoxor.w",
    generic_only
)]
struct AmoxorWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoxor.w.aq`
#[mlir::op(
    "a.amoxor.w.aq",
    generic_only
)]
struct AmoxorWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoxor.w.rl`
#[mlir::op(
    "a.amoxor.w.rl",
    generic_only
)]
struct AmoxorWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoxor.w.aqrl`
#[mlir::op(
    "a.amoxor.w.aqrl",
    generic_only
)]
struct AmoxorWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoand.w`
#[mlir::op(
    "a.amoand.w",
    generic_only
)]
struct AmoandWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoand.w.aq`
#[mlir::op(
    "a.amoand.w.aq",
    generic_only
)]
struct AmoandWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoand.w.rl`
#[mlir::op(
    "a.amoand.w.rl",
    generic_only
)]
struct AmoandWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoand.w.aqrl`
#[mlir::op(
    "a.amoand.w.aqrl",
    generic_only
)]
struct AmoandWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoor.w`
#[mlir::op(
    "a.amoor.w",
    generic_only
)]
struct AmoorWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoor.w.aq`
#[mlir::op(
    "a.amoor.w.aq",
    generic_only
)]
struct AmoorWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoor.w.rl`
#[mlir::op(
    "a.amoor.w.rl",
    generic_only
)]
struct AmoorWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amoor.w.aqrl`
#[mlir::op(
    "a.amoor.w.aqrl",
    generic_only
)]
struct AmoorWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomin.w`
#[mlir::op(
    "a.amomin.w",
    generic_only
)]
struct AmominWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomin.w.aq`
#[mlir::op(
    "a.amomin.w.aq",
    generic_only
)]
struct AmominWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomin.w.rl`
#[mlir::op(
    "a.amomin.w.rl",
    generic_only
)]
struct AmominWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomin.w.aqrl`
#[mlir::op(
    "a.amomin.w.aqrl",
    generic_only
)]
struct AmominWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomax.w`
#[mlir::op(
    "a.amomax.w",
    generic_only
)]
struct AmomaxWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomax.w.aq`
#[mlir::op(
    "a.amomax.w.aq",
    generic_only
)]
struct AmomaxWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomax.w.rl`
#[mlir::op(
    "a.amomax.w.rl",
    generic_only
)]
struct AmomaxWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomax.w.aqrl`
#[mlir::op(
    "a.amomax.w.aqrl",
    generic_only
)]
struct AmomaxWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amominu.w`
#[mlir::op(
    "a.amominu.w",
    generic_only
)]
struct AmominuWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amominu.w.aq`
#[mlir::op(
    "a.amominu.w.aq",
    generic_only
)]
struct AmominuWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amominu.w.rl`
#[mlir::op(
    "a.amominu.w.rl",
    generic_only
)]
struct AmominuWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amominu.w.aqrl`
#[mlir::op(
    "a.amominu.w.aqrl",
    generic_only
)]
struct AmominuWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomaxu.w`
#[mlir::op(
    "a.amomaxu.w",
    generic_only
)]
struct AmomaxuWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomaxu.w.aq`
#[mlir::op(
    "a.amomaxu.w.aq",
    generic_only
)]
struct AmomaxuWAqOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomaxu.w.rl`
#[mlir::op(
    "a.amomaxu.w.rl",
    generic_only
)]
struct AmomaxuWRlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `amomaxu.w.aqrl`
#[mlir::op(
    "a.amomaxu.w.aqrl",
    generic_only
)]
struct AmomaxuWAqrlOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
