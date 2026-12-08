//! `xtheadmac` 方言的语法：内置扩展 [`XTheadMac`](crate::feature::xthead::mac::XTheadMac) 的每条指令一个高层 op（只有通用形式，选指令前的 SSA 值）；同一方言里还注册了它的机器级 op（见 `feature/xthead`）。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("xtheadmac")]
struct XtheadmacDialect;

impl Syntax for crate::feature::xthead::mac::XTheadMac {
    fn register(dialects: &mut Dialects) {
        let mut d = XtheadmacDialect::default();
        d.register_op::<ThMulaOp>();
        d.register_op::<ThMulsOp>();
        d.register_op::<ThMulahOp>();
        d.register_op::<ThMulshOp>();
        <crate::feature::xthead::mac::XTheadMac as crate::feature::xthead::XtTable>::register_ops(&mut d);
        dialects.add(d);
    }
}

/// `th.mula`
#[mlir::op(
    "xtheadmac.th.mula",
    generic_only
)]
struct ThMulaOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.muls`
#[mlir::op(
    "xtheadmac.th.muls",
    generic_only
)]
struct ThMulsOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.mulah`
#[mlir::op(
    "xtheadmac.th.mulah",
    generic_only
)]
struct ThMulahOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `th.mulsh`
#[mlir::op(
    "xtheadmac.th.mulsh",
    generic_only
)]
struct ThMulshOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
