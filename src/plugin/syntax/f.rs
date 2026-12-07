//! `f` 方言的语法：内置扩展 [`Float`](crate::feature::Float) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("f")]
struct FDialect;

impl Syntax for crate::feature::Float {
    fn register(dialects: &mut Dialects) {
        let mut d = FDialect::default();
        d.register_op::<FlwOp>();
        d.register_op::<FswOp>();
        d.register_op::<FmaddSOp>();
        d.register_op::<FmsubSOp>();
        d.register_op::<FnmsubSOp>();
        d.register_op::<FnmaddSOp>();
        d.register_op::<FaddSOp>();
        d.register_op::<FsubSOp>();
        d.register_op::<FmulSOp>();
        d.register_op::<FdivSOp>();
        d.register_op::<FsqrtSOp>();
        d.register_op::<FsgnjSOp>();
        d.register_op::<FsgnjnSOp>();
        d.register_op::<FsgnjxSOp>();
        d.register_op::<FminSOp>();
        d.register_op::<FmaxSOp>();
        d.register_op::<FcvtWSOp>();
        d.register_op::<FcvtWuSOp>();
        d.register_op::<FmvXWOp>();
        d.register_op::<FeqSOp>();
        d.register_op::<FltSOp>();
        d.register_op::<FleSOp>();
        d.register_op::<FclassSOp>();
        d.register_op::<FcvtSWOp>();
        d.register_op::<FcvtSWuOp>();
        d.register_op::<FmvWXOp>();
        d.register_op::<FrcsrOp>();
        d.register_op::<FrsrOp>();
        d.register_op::<FrrmOp>();
        d.register_op::<FrflagsOp>();
        d.register_op::<FscsrOp>();
        d.register_op::<FssrOp>();
        d.register_op::<FsrmOp>();
        d.register_op::<FsflagsOp>();
        dialects.add(d);
    }
}

/// `flw`
#[mlir::op(
    "f.flw",
    generic_only
)]
struct FlwOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsw`
#[mlir::op(
    "f.fsw",
    generic_only
)]
struct FswOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmadd.s`
#[mlir::op(
    "f.fmadd.s",
    generic_only
)]
struct FmaddSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmsub.s`
#[mlir::op(
    "f.fmsub.s",
    generic_only
)]
struct FmsubSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fnmsub.s`
#[mlir::op(
    "f.fnmsub.s",
    generic_only
)]
struct FnmsubSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fnmadd.s`
#[mlir::op(
    "f.fnmadd.s",
    generic_only
)]
struct FnmaddSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fadd.s`
#[mlir::op(
    "f.fadd.s",
    generic_only
)]
struct FaddSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsub.s`
#[mlir::op(
    "f.fsub.s",
    generic_only
)]
struct FsubSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmul.s`
#[mlir::op(
    "f.fmul.s",
    generic_only
)]
struct FmulSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fdiv.s`
#[mlir::op(
    "f.fdiv.s",
    generic_only
)]
struct FdivSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsqrt.s`
#[mlir::op(
    "f.fsqrt.s",
    generic_only
)]
struct FsqrtSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsgnj.s`
#[mlir::op(
    "f.fsgnj.s",
    generic_only
)]
struct FsgnjSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsgnjn.s`
#[mlir::op(
    "f.fsgnjn.s",
    generic_only
)]
struct FsgnjnSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsgnjx.s`
#[mlir::op(
    "f.fsgnjx.s",
    generic_only
)]
struct FsgnjxSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmin.s`
#[mlir::op(
    "f.fmin.s",
    generic_only
)]
struct FminSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmax.s`
#[mlir::op(
    "f.fmax.s",
    generic_only
)]
struct FmaxSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.w.s`
#[mlir::op(
    "f.fcvt.w.s",
    generic_only
)]
struct FcvtWSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.wu.s`
#[mlir::op(
    "f.fcvt.wu.s",
    generic_only
)]
struct FcvtWuSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmv.x.w`
#[mlir::op(
    "f.fmv.x.w",
    generic_only
)]
struct FmvXWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `feq.s`
#[mlir::op(
    "f.feq.s",
    generic_only
)]
struct FeqSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `flt.s`
#[mlir::op(
    "f.flt.s",
    generic_only
)]
struct FltSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fle.s`
#[mlir::op(
    "f.fle.s",
    generic_only
)]
struct FleSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fclass.s`
#[mlir::op(
    "f.fclass.s",
    generic_only
)]
struct FclassSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.s.w`
#[mlir::op(
    "f.fcvt.s.w",
    generic_only
)]
struct FcvtSWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.s.wu`
#[mlir::op(
    "f.fcvt.s.wu",
    generic_only
)]
struct FcvtSWuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmv.w.x`
#[mlir::op(
    "f.fmv.w.x",
    generic_only
)]
struct FmvWXOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `frcsr`（伪指令）
#[mlir::op(
    "f.frcsr",
    generic_only
)]
struct FrcsrOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `frsr`（伪指令）
#[mlir::op(
    "f.frsr",
    generic_only
)]
struct FrsrOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `frrm`（伪指令）
#[mlir::op(
    "f.frrm",
    generic_only
)]
struct FrrmOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `frflags`（伪指令）
#[mlir::op(
    "f.frflags",
    generic_only
)]
struct FrflagsOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fscsr`（伪指令）
#[mlir::op(
    "f.fscsr",
    generic_only
)]
struct FscsrOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fssr`（伪指令）
#[mlir::op(
    "f.fssr",
    generic_only
)]
struct FssrOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsrm`（伪指令）
#[mlir::op(
    "f.fsrm",
    generic_only
)]
struct FsrmOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsflags`（伪指令）
#[mlir::op(
    "f.fsflags",
    generic_only
)]
struct FsflagsOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
