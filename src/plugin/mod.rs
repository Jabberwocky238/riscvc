//! 插件接口（照 MLIR 的 Dialect / DialectRegistry / Pass / PassManager）：⛔ 静态注册，编进二进制（不加载 `.so`）。
//!
//! ```text
//! Registry::default()                 内置：llvm 方言、dce（见 passes.rs）
//!   .dialect(&MyDialect)              方言：注册语法（mliruno::format 的 op 结构体）+ 把本方言的 op 下降成内部 IR
//!   .pass(&MyPass)                    pass：在内部 IR 上做变换
//! reg.parse(text)?                    MLIR 文本 ⇒ ir::Module（函数体里的 op 按命名空间交给方言）；
//!                                     有 llvm / builtin / 插件方言以外的 op ⇒ 先经 mliruno::pass 按 [`LOWERING`] 下降
//! reg.import(cx, &mut ssa)?           mliruno::format 的 SsaCfg ⇒ ir::Module（⛔ 经文本）：上游自己的 pass 跑完，接着在同一份 IR 上下降
//!   .lowering("builtin.module(…)")    换掉那条下降流水线（mlir-opt 的 `--pass-pipeline` 写法）
//! reg.run(&mut module, &["dce", …])?   按名字跑一串 pass
//! ```
//!
//! 下降：[`Dialect::lower`] 拿到 [`Lowering`]，读操作数 / 结果 / 属性，`emit` 出内部指令（可以多条、可以开临时值）。

mod pipeline;
mod syntax;

pub use crate::ir::Lowering;
pub use syntax::Syntax;
use crate::ir::{Error, Module};
use mliruno::context::{Context, OpId, OperationState, Str};
use mliruno::format::{At, Dialects, Exec, SsaCfg, dialect};
use mliruno::pass::PassCx;
use mliruno::moremath::ThreadSingle;
pub use crate::opt::{DCE, Dce, GVN, Gvn, LICM, Licm, MEM2REG, Mem2Reg, Pass, SCCP, SIMPLIFY, Sccp, Simplify};

/// ⭐ 方言插件。
pub trait Dialect {
    /// 命名空间：`llvm.add` 的 `llvm`。
    fn namespace(&self) -> &str;

    /// 向 mliruno::format 注册本方言的 op 结构体（`dialects.add(..)`）。缺省不注册：本方言的 op 读不进文本
    /// （mliruno::format 不收未注册的 op），只能经 [`Registry::import`] 从建好的 SsaCfg 进来。
    fn register(&self, dialects: &mut Dialects) {
        let _ = dialects;
    }

    /// 函数体里的一条本方言 op ⇒ 内部指令。
    fn lower(&self, cx: &mut Lowering<'_, '_>) -> Result<(), Error>;
}

/// 内置的 `llvm` 方言：语法由 mliruno::format（`dialect!(Llvm)`）注册，下降走 `ir::convert`。
pub struct Llvm;

impl Dialect for Llvm {
    fn namespace(&self) -> &str {
        "llvm"
    }

    fn lower(&self, cx: &mut Lowering<'_, '_>) -> Result<(), Error> {
        cx.llvm()
    }
}

/// ⭐ 内置扩展的官方插件方言：命名空间 = 扩展名（`xtheadsync`、`xtheadcmo`、`m` …），op = `<扩展名>.<助记符>`
/// （`xtheadsync.th.sync.i`、`xtheadcmo.th.dcache.ipa %line`；参数全是整数寄存器的伪指令也收，如 `zicsr.rdcycle`），⛔ 表里没有的助记符；下降成 [`Op::Custom`](crate::ir::Op::Custom)，
/// 选指令走同一个模块（[`crate::ext::Module::select`]）。用法：`reg.dialect(&builtin::XTHEADSYNC)`，并把模块挂进目标。
/// 语法经表的 [`Syntax`] 注册（内置的表见 `syntax/`）。
impl<T: crate::ext::Semantics + Syntax> Dialect for crate::ext::Std<T> {
    fn namespace(&self) -> &str {
        crate::ext::Module::name(self)
    }

    fn register(&self, dialects: &mut Dialects) {
        T::register(dialects);
    }

    fn lower(&self, cx: &mut Lowering<'_, '_>) -> Result<(), Error> {
        let name = cx.name();
        let known = name.strip_prefix(self.namespace()).and_then(|m| m.strip_prefix('.')).is_some_and(|m| m.parse::<T>().is_ok() || crate::ext::Std::<T>::knows_register_pseudo(m));
        if !known {
            return Err(Error::Op { op: String::from(name), why: format!("`{}` 扩展里没有这条指令", self.namespace()) });
        }
        cx.custom()
    }
}

/// 玄铁扩展的插件方言：同 [`crate::ext::Std`] 的那份（`<扩展名>.<助记符>` 下降成 [`Op::Custom`](crate::ir::Op::Custom)），
/// 另外方言里还有它的机器级 op（`<扩展名>.th_<助记符>`，见 `feature/xthead`）。
impl<E: crate::feature::xthead::XtTable + Syntax> Dialect for crate::feature::xthead::Xt<E> {
    fn namespace(&self) -> &str {
        E::NAME
    }

    fn register(&self, dialects: &mut Dialects) {
        E::register(dialects);
    }

    fn lower(&self, cx: &mut Lowering<'_, '_>) -> Result<(), Error> {
        let name = cx.name();
        let known = name.strip_prefix(E::NAME).and_then(|m| m.strip_prefix('.')).is_some_and(crate::feature::xthead::Xt::<E>::knows_mnemonic);
        if !known {
            return Err(Error::Op { op: String::from(name), why: format!("`{}` 扩展里没有这条指令", E::NAME) });
        }
        cx.custom()
    }
}

/// ⭐ 缺省的下降流水线（mliruno::pass，与 mlir-opt 同名同义）：高层方言 ⇒ llvm 方言，index 按 RV32 取 32 位。
/// 只在模块里有 llvm / builtin / 插件方言以外的 op 时才跑，纯 llvm 方言的输入原样走。
/// expand-strided-metadata 放最前：它把 subview 一类的偏移 / 步长算成 `affine.apply`，要由后面的 lower-affine 下降。
pub const LOWERING: &str = "builtin.module(expand-strided-metadata, lower-affine, convert-scf-to-cf, convert-math-to-llvm, convert-math-to-libm, \
    finalize-memref-to-llvm{index-bitwidth=32}, convert-arith-to-llvm{index-bitwidth=32}, \
    convert-index-to-llvm{index-bitwidth=32}, convert-cf-to-llvm{index-bitwidth=32}, convert-func-to-llvm{index-bitwidth=32}, \
    convert-ub-to-llvm{index-bitwidth=32}, reconcile-unrealized-casts)";

/// ⭐ 方言与 pass 的注册表（借用插件，不持有）。
pub struct Registry<'p> {
    dialects: Vec<&'p dyn Dialect>,
    passes: Vec<&'p dyn Pass>,
    /// 高层方言的下降流水线（mliruno::pass 的 `--pass-pipeline` 文本）。
    lowering: &'p str,
    /// 下降之后、转内部 IR 之前，对整个模块跑的 mliruno::pass 优化流水线（缺省不跑）。
    optimizing: Option<&'p str>,
}

impl Default for Registry<'_> {
    /// 内置的 `llvm` 方言与 pass。
    fn default() -> Self {
        Self { dialects: vec![&Llvm], passes: vec![&MEM2REG, &GVN, &SCCP, &SIMPLIFY, &LICM, &DCE], lowering: LOWERING, optimizing: None }
    }
}

impl<'p> Registry<'p> {
    /// 什么都没注册。
    #[must_use]
    pub const fn empty() -> Self {
        Self { dialects: Vec::new(), passes: Vec::new(), lowering: LOWERING, optimizing: None }
    }

    /// 注册方言（同命名空间的换掉）。
    pub fn dialect(&mut self, d: &'p dyn Dialect) -> &mut Self {
        self.dialects.retain(|x| x.namespace() != d.namespace());
        self.dialects.push(d);
        self
    }

    /// 注册 pass（同名的换掉）。
    pub fn pass(&mut self, p: &'p dyn Pass) -> &mut Self {
        self.passes.retain(|x| x.name() != p.name());
        self.passes.push(p);
        self
    }

    /// 换掉高层方言的下降流水线（`builtin.module(…)`）。
    pub fn lowering(&mut self, pipeline: &'p str) -> &mut Self {
        self.lowering = pipeline;
        self
    }

    /// 转内部 IR 之前在 MLIR 层跑的 mliruno::pass 优化流水线（`builtin.module(…)`）。
    pub fn optimizing(&mut self, pipeline: &'p str) -> &mut Self {
        self.optimizing = Some(pipeline);
        self
    }

    /// 有没有 MLIR 层的优化流水线。
    #[must_use]
    pub const fn optimizes(&self) -> bool {
        self.optimizing.is_some()
    }

    /// 按命名空间找方言。
    #[must_use]
    pub fn find_dialect(&self, ns: &str) -> Option<&'p dyn Dialect> {
        self.dialects.iter().copied().find(|d| d.namespace() == ns)
    }

    /// 按名字找 pass。
    #[must_use]
    pub fn find_pass(&self, name: &str) -> Option<&'p dyn Pass> {
        self.passes.iter().copied().find(|p| p.name() == name)
    }

    pub fn dialects(&self) -> impl Iterator<Item = &'p dyn Dialect> + '_ {
        self.dialects.iter().copied()
    }

    pub fn passes(&self) -> impl Iterator<Item = &'p dyn Pass> + '_ {
        self.passes.iter().copied()
    }

    /// mliruno::format 的方言表：上游方言 + 各插件注册的语法。
    #[must_use]
    pub fn syntax(&self) -> Dialects {
        let mut d = Dialects::new();
        d.add(dialect!(Affine));
        d.add(dialect!(Arith));
        d.add(dialect!(Bufferization));
        d.add(dialect!(Builtin));
        d.add(dialect!(Cf));
        d.add(dialect!(Complex));
        d.add(dialect!(Func));
        d.add(dialect!(Index));
        d.add(dialect!(Linalg));
        d.add(dialect!(Llvm));
        d.add(dialect!(Math));
        d.add(dialect!(Memref));
        d.add(dialect!(Scf));
        d.add(dialect!(Tensor));
        d.add(dialect!(Ub));
        d.add(dialect!(Vector));
        for p in &self.dialects {
            p.register(&mut d);
        }
        d
    }

    /// 这个名字的 op 要不要先经 mliruno::pass 下降：`llvm` / `builtin` / 注册的插件方言之外的。
    fn foreign(&self, name: &str) -> bool {
        let ns = name.split_once('.').map_or(name, |(ns, _)| ns);
        ns != "builtin" && self.find_dialect(ns).is_none()
    }

    /// 要不要先经 mliruno::pass 下降：有 `llvm` / `builtin` / 注册的插件方言之外的 op。
    #[must_use]
    pub fn needs_lowering(&self, ssa: &SsaCfg<'_>) -> bool {
        ssa.all_ops().any(|o| self.foreign(ssa.op(o).name()))
    }

    /// 在 `ssa` 上原地跑 [`Registry::lowering`]（`lower` 时）与 [`Registry::optimizing`]（有的话），任务交给 `x`。
    /// 顶层没有 `builtin.module` 时先包一个（下降要往模块里补声明、全局）。
    fn passes_on(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, lower: bool, x: &dyn Exec) -> Result<(), Error> {
        let pipelines: Vec<&str> = lower.then_some(self.lowering).into_iter().chain(self.optimizing).collect();
        if pipelines.is_empty() {
            return Ok(());
        }
        Self::wrap_module(cx, ssa);
        for p in pipelines {
            let pm = pipeline::parse(p).map_err(Error::Parse)?;
            pm.run(cx, ssa, x).map_err(|e| Error::Parse(format!("mliruno::pass：{e}")))?;
        }
        Ok(())
    }

    /// 顶层的 op 不在 `builtin.module` 里 ⇒ 挪进一个新建的 `builtin.module`。
    fn wrap_module(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>) {
        let top = ssa.top();
        let ops: Vec<OpId> = ssa.block(top).ops().collect();
        if ops.iter().any(|&o| ssa.op(o).name() == "builtin.module") {
            return;
        }
        let mut state = OperationState::default().region();
        state.kind = cx.dialects().kind_of("builtin.module");
        let m = ssa.create(Str::from("builtin.module"), state);
        let r = ssa.op(m).region(0);
        let body = ssa.region_mut(r).add_block();
        for o in ops {
            ssa.op_mut(o).move_to(At::End(body));
        }
        ssa.op_mut(m).insert(At::End(top));
    }

    /// ⭐ MLIR 文本 ⇒ 内部 IR，单线程（[`ThreadSingle`]）；要并行用 [`Registry::parse_in`]。
    pub fn parse(&self, text: &str) -> Result<Module, Error> {
        self.parse_in(text, &ThreadSingle)
    }

    /// ⭐ MLIR 文本 ⇒ 内部 IR：解析、pass 都在执行器 `x`（通常是一个 `ThreadMulti`）上并行，结果与单线程的相同。
    pub fn parse_in(&self, text: &str, x: &dyn Exec) -> Result<Module, Error> {
        let dialects = self.syntax();
        let mut ctx = Context::new();
        dialects.declare_traits(&mut ctx);
        let mut ssa = dialects.parse(&ctx, text, x).map_err(|e| Error::Parse(e.to_string()))?;
        self.import_in(PassCx::new(&ctx, &dialects), &mut ssa, x)
    }

    /// ⭐ mliruno::format 的 IR ⇒ 内部 IR，⛔ 经文本：上游在 `ssa` 上跑完自己的 pass，这里接着原地跑
    /// [`Registry::lowering`]（有 `llvm` / `builtin` / 插件方言之外的 op 时）与 [`Registry::optimizing`]，再转内部 IR。
    /// `cx` 的方言表要含下降用到的方言（[`Registry::syntax`] 就是）。
    pub fn import(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>) -> Result<Module, Error> {
        self.import_in(cx, ssa, &ThreadSingle)
    }

    /// [`Registry::import`]，pass 在 `x` 上并行。
    pub fn import_in(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, x: &dyn Exec) -> Result<Module, Error> {
        let lower = self.needs_lowering(ssa);
        self.passes_on(cx, ssa, lower, x)?;
        Module::convert(ssa, self)
    }

    /// ⭐ 按名字依次跑 pass（同 `mlir-opt --pass-pipeline`）。
    pub fn run(&self, m: &mut Module, pipeline: &[&str]) -> Result<(), Error> {
        for name in pipeline {
            let p = self.find_pass(name).ok_or_else(|| Error::Parse(format!("没有注册 pass `{name}`")))?;
            p.run(m).map_err(|e| Error::Op { op: format!("pass {name}"), why: e.to_string() })?;
        }
        Ok(())
    }
}
