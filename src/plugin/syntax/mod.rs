//! 内置扩展方言的语法：mliruno::format 只收注册了的 op，每个扩展一个方言、每条指令一个 op 结构体（见各文件）。

mod a;
mod d;
mod f;
mod m;
mod xtheadba;
mod xtheadbb;
mod xtheadbs;
mod xtheadcmo;
mod xtheadcondmov;
mod xtheadfmemidx;
mod xtheadmac;
mod xtheadmemidx;
mod xtheadmempair;
mod xtheadsync;
mod zicsr;
mod zmmul;

use mliruno::format::Dialects;

/// ⭐ 指令表在 MLIR 里的语法：[`Std<T>`](crate::ext::Std) 作为插件方言时，经它向 mliruno::format 注册本扩展的 op。
/// 外部扩展的表要进 MLIR 就自己写 op 结构体在这里注册；只下降不读文本的写个空实现即可。
pub trait Syntax {
    /// 注册本扩展的方言与 op。缺省不注册（op 读不进文本，只能经 [`Registry::import`](super::Registry::import) 从建好的 IR 进来）。
    fn register(dialects: &mut Dialects) {
        let _ = dialects;
    }
}
