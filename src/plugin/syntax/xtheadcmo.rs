//! `xtheadcmo` 方言的语法：内置扩展 [`XTheadCmo`](crate::feature::xthead::cmo::XTheadCmo) 的每条指令一个高层 op（只有通用形式，选指令前的 SSA 值）；同一方言里还注册了它的机器级 op（见 `feature/xthead`）。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadcmo")]
struct XtheadcmoDialect;

impl Syntax for crate::feature::xthead::cmo::XTheadCmo {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadcmoDialect::default();
        d.register_op::<ThDcacheCswOp>();
        d.register_op::<ThDcacheIswOp>();
        d.register_op::<ThDcacheCiswOp>();
        d.register_op::<ThDcacheCval1Op>();
        d.register_op::<ThDcacheCvaOp>();
        d.register_op::<ThDcacheIvaOp>();
        d.register_op::<ThDcacheCivaOp>();
        d.register_op::<ThDcacheCpal1Op>();
        d.register_op::<ThDcacheCpaOp>();
        d.register_op::<ThDcacheIpaOp>();
        d.register_op::<ThDcacheCipaOp>();
        d.register_op::<ThIcacheIvaOp>();
        d.register_op::<ThIcacheIpaOp>();
        d.register_op::<ThDcacheCallOp>();
        d.register_op::<ThDcacheIallOp>();
        d.register_op::<ThDcacheCiallOp>();
        d.register_op::<ThIcacheIallOp>();
        d.register_op::<ThIcacheIallsOp>();
        d.register_op::<ThL2cacheCallOp>();
        d.register_op::<ThL2cacheIallOp>();
        d.register_op::<ThL2cacheCiallOp>();
        <crate::feature::xthead::cmo::XTheadCmo as crate::feature::xthead::XtTable>::register_ops(&mut d);
        dialects.add(d);
    }
}

/// `th.dcache.csw`
#[mlir::op(
    "xtheadcmo.th.dcache.csw",
    generic_only
)]
struct ThDcacheCswOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.isw`
#[mlir::op(
    "xtheadcmo.th.dcache.isw",
    generic_only
)]
struct ThDcacheIswOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.cisw`
#[mlir::op(
    "xtheadcmo.th.dcache.cisw",
    generic_only
)]
struct ThDcacheCiswOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.cval1`
#[mlir::op(
    "xtheadcmo.th.dcache.cval1",
    generic_only
)]
struct ThDcacheCval1Op {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.cva`
#[mlir::op(
    "xtheadcmo.th.dcache.cva",
    generic_only
)]
struct ThDcacheCvaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.iva`
#[mlir::op(
    "xtheadcmo.th.dcache.iva",
    generic_only
)]
struct ThDcacheIvaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.civa`
#[mlir::op(
    "xtheadcmo.th.dcache.civa",
    generic_only
)]
struct ThDcacheCivaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.cpal1`
#[mlir::op(
    "xtheadcmo.th.dcache.cpal1",
    generic_only
)]
struct ThDcacheCpal1Op {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.cpa`
#[mlir::op(
    "xtheadcmo.th.dcache.cpa",
    generic_only
)]
struct ThDcacheCpaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.ipa`
#[mlir::op(
    "xtheadcmo.th.dcache.ipa",
    generic_only
)]
struct ThDcacheIpaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.cipa`
#[mlir::op(
    "xtheadcmo.th.dcache.cipa",
    generic_only
)]
struct ThDcacheCipaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.icache.iva`
#[mlir::op(
    "xtheadcmo.th.icache.iva",
    generic_only
)]
struct ThIcacheIvaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.icache.ipa`
#[mlir::op(
    "xtheadcmo.th.icache.ipa",
    generic_only
)]
struct ThIcacheIpaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.call`
#[mlir::op(
    "xtheadcmo.th.dcache.call",
    generic_only
)]
struct ThDcacheCallOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.iall`
#[mlir::op(
    "xtheadcmo.th.dcache.iall",
    generic_only
)]
struct ThDcacheIallOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.dcache.ciall`
#[mlir::op(
    "xtheadcmo.th.dcache.ciall",
    generic_only
)]
struct ThDcacheCiallOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.icache.iall`
#[mlir::op(
    "xtheadcmo.th.icache.iall",
    generic_only
)]
struct ThIcacheIallOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.icache.ialls`
#[mlir::op(
    "xtheadcmo.th.icache.ialls",
    generic_only
)]
struct ThIcacheIallsOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.l2cache.call`
#[mlir::op(
    "xtheadcmo.th.l2cache.call",
    generic_only
)]
struct ThL2cacheCallOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.l2cache.iall`
#[mlir::op(
    "xtheadcmo.th.l2cache.iall",
    generic_only
)]
struct ThL2cacheIallOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.l2cache.ciall`
#[mlir::op(
    "xtheadcmo.th.l2cache.ciall",
    generic_only
)]
struct ThL2cacheCiallOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
