//! `d` 方言的语法：内置扩展 [`Double`](crate::feature::Double) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。
//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。
//!
//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。
use super::Syntax;
use mliruno::context::{Type, ValueId};
use mliruno::format::{Dialect as _, Dialects, mlir};

#[mlir::dialect("d")]
struct DDialect;

impl Syntax for crate::feature::Double {
    fn register(dialects: &mut Dialects) {
        let mut d = DDialect::default();
        d.register_op::<FldOp>();
        d.register_op::<FsdOp>();
        d.register_op::<FmaddDOp>();
        d.register_op::<FmsubDOp>();
        d.register_op::<FnmsubDOp>();
        d.register_op::<FnmaddDOp>();
        d.register_op::<FaddDOp>();
        d.register_op::<FsubDOp>();
        d.register_op::<FmulDOp>();
        d.register_op::<FdivDOp>();
        d.register_op::<FsqrtDOp>();
        d.register_op::<FsgnjDOp>();
        d.register_op::<FsgnjnDOp>();
        d.register_op::<FsgnjxDOp>();
        d.register_op::<FminDOp>();
        d.register_op::<FmaxDOp>();
        d.register_op::<FcvtSDOp>();
        d.register_op::<FcvtDSOp>();
        d.register_op::<FeqDOp>();
        d.register_op::<FltDOp>();
        d.register_op::<FleDOp>();
        d.register_op::<FclassDOp>();
        d.register_op::<FcvtWDOp>();
        d.register_op::<FcvtWuDOp>();
        d.register_op::<FcvtDWOp>();
        d.register_op::<FcvtDWuOp>();
        dialects.add(d);
    }
}

/// `fld`
#[mlir::op(
    "d.fld",
    generic_only
)]
struct FldOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsd`
#[mlir::op(
    "d.fsd",
    generic_only
)]
struct FsdOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmadd.d`
#[mlir::op(
    "d.fmadd.d",
    generic_only
)]
struct FmaddDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmsub.d`
#[mlir::op(
    "d.fmsub.d",
    generic_only
)]
struct FmsubDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fnmsub.d`
#[mlir::op(
    "d.fnmsub.d",
    generic_only
)]
struct FnmsubDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fnmadd.d`
#[mlir::op(
    "d.fnmadd.d",
    generic_only
)]
struct FnmaddDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fadd.d`
#[mlir::op(
    "d.fadd.d",
    generic_only
)]
struct FaddDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsub.d`
#[mlir::op(
    "d.fsub.d",
    generic_only
)]
struct FsubDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmul.d`
#[mlir::op(
    "d.fmul.d",
    generic_only
)]
struct FmulDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fdiv.d`
#[mlir::op(
    "d.fdiv.d",
    generic_only
)]
struct FdivDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsqrt.d`
#[mlir::op(
    "d.fsqrt.d",
    generic_only
)]
struct FsqrtDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsgnj.d`
#[mlir::op(
    "d.fsgnj.d",
    generic_only
)]
struct FsgnjDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsgnjn.d`
#[mlir::op(
    "d.fsgnjn.d",
    generic_only
)]
struct FsgnjnDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fsgnjx.d`
#[mlir::op(
    "d.fsgnjx.d",
    generic_only
)]
struct FsgnjxDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmin.d`
#[mlir::op(
    "d.fmin.d",
    generic_only
)]
struct FminDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fmax.d`
#[mlir::op(
    "d.fmax.d",
    generic_only
)]
struct FmaxDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.s.d`
#[mlir::op(
    "d.fcvt.s.d",
    generic_only
)]
struct FcvtSDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.d.s`
#[mlir::op(
    "d.fcvt.d.s",
    generic_only
)]
struct FcvtDSOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `feq.d`
#[mlir::op(
    "d.feq.d",
    generic_only
)]
struct FeqDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `flt.d`
#[mlir::op(
    "d.flt.d",
    generic_only
)]
struct FltDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fle.d`
#[mlir::op(
    "d.fle.d",
    generic_only
)]
struct FleDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fclass.d`
#[mlir::op(
    "d.fclass.d",
    generic_only
)]
struct FclassDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.w.d`
#[mlir::op(
    "d.fcvt.w.d",
    generic_only
)]
struct FcvtWDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.wu.d`
#[mlir::op(
    "d.fcvt.wu.d",
    generic_only
)]
struct FcvtWuDOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.d.w`
#[mlir::op(
    "d.fcvt.d.w",
    generic_only
)]
struct FcvtDWOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}

/// `fcvt.d.wu`
#[mlir::op(
    "d.fcvt.d.wu",
    generic_only
)]
struct FcvtDWuOp {
    args: Vec<ValueId>,
    res: Vec<Type<'static>>,
}
