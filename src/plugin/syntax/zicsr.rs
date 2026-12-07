//! `zicsr` 方言的语法：内置扩展 [`Zicsr`](crate::feature::Zicsr) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("zicsr")]
struct ZicsrDialect;

impl Syntax for crate::feature::Zicsr {
    fn register(dialects: &mut Dialects) {
        let mut d = ZicsrDialect::default();
        d.register_op::<CsrrwOp>();
        d.register_op::<CsrrsOp>();
        d.register_op::<CsrrcOp>();
        d.register_op::<CsrrwiOp>();
        d.register_op::<CsrrsiOp>();
        d.register_op::<CsrrciOp>();
        d.register_op::<RdcycleOp>();
        d.register_op::<RdtimeOp>();
        d.register_op::<RdinstretOp>();
        d.register_op::<RdcyclehOp>();
        d.register_op::<RdtimehOp>();
        d.register_op::<RdinstrethOp>();
        dialects.add(d);
    }
}

/// `csrrw`
#[mlir::op(
    "zicsr.csrrw",
    generic_only
)]
struct CsrrwOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `csrrs`
#[mlir::op(
    "zicsr.csrrs",
    generic_only
)]
struct CsrrsOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `csrrc`
#[mlir::op(
    "zicsr.csrrc",
    generic_only
)]
struct CsrrcOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `csrrwi`
#[mlir::op(
    "zicsr.csrrwi",
    generic_only
)]
struct CsrrwiOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `csrrsi`
#[mlir::op(
    "zicsr.csrrsi",
    generic_only
)]
struct CsrrsiOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `csrrci`
#[mlir::op(
    "zicsr.csrrci",
    generic_only
)]
struct CsrrciOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `rdcycle`（伪指令）
#[mlir::op(
    "zicsr.rdcycle",
    generic_only
)]
struct RdcycleOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `rdtime`（伪指令）
#[mlir::op(
    "zicsr.rdtime",
    generic_only
)]
struct RdtimeOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `rdinstret`（伪指令）
#[mlir::op(
    "zicsr.rdinstret",
    generic_only
)]
struct RdinstretOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `rdcycleh`（伪指令）
#[mlir::op(
    "zicsr.rdcycleh",
    generic_only
)]
struct RdcyclehOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `rdtimeh`（伪指令）
#[mlir::op(
    "zicsr.rdtimeh",
    generic_only
)]
struct RdtimehOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `rdinstreth`（伪指令）
#[mlir::op(
    "zicsr.rdinstreth",
    generic_only
)]
struct RdinstrethOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
