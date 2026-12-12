//! mliruno::pass 管线的文字写法（同 mlir-opt 的 `--pass-pipeline`）⇒ [`PassManager`]：
//! `builtin.module(lower-affine, func.func(canonicalize), finalize-memref-to-llvm{index-bitwidth=32})`。
//!
//! 元素是 `op名(子管线)`（嵌套：对这类直接子 op 并行）或 `pass名{k=v …}`；最外层的 `op名(..)` 是根锚点。

use mliruno::pass::{
    AffineToScf, ArithToLlvm, Canonicalize, CfToLlvm, CommonSubexpressionElimination, ExpandStridedMetadata, FuncToLlvm, IndexToLlvm, LlvmTypes, MathToLibm, MathToLlvm,
    MemRefToLlvm, PassManager, ReconcileUnrealizedCasts, RegionSimplify, ScfToCf, TrivialDeadCodeElimination, UbToLlvm,
};

/// 解析整条管线。
pub(super) fn parse(text: &str) -> Result<PassManager, String> {
    let mut c = Cursor { src: text.trim().trim_matches('"'), pos: 0 };
    let pm = c.root()?;
    c.ws();
    if c.pos != c.src.len() {
        return c.err("多余的内容");
    }
    Ok(pm)
}

/// 读游标
struct Cursor<'s> {
    src: &'s str,
    pos: usize,
}

impl Cursor<'_> {
    fn ws(&mut self) {
        let rest = &self.src[self.pos..];
        self.pos += rest.len() - rest.trim_start().len();
    }

    fn eat(&mut self, c: char) -> bool {
        self.ws();
        if self.src[self.pos..].starts_with(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("管线第 {} 个字符：{msg}", self.pos + 1))
    }

    fn name(&mut self) -> Result<&str, String> {
        self.ws();
        let start = self.pos;
        let len = self.src[start..].find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))).unwrap_or(self.src.len() - start);
        if len == 0 {
            return self.err("这里应是 op 名或 pass 名");
        }
        self.pos += len;
        Ok(&self.src[start..self.pos])
    }

    /// 根：`op名(子管线)` 锚定在顶层的这类 op 上；单独的 pass 列表不限定 op
    fn root(&mut self) -> Result<PassManager, String> {
        let save = self.pos;
        let anchor = self.name()?.to_string();
        if self.eat('(') {
            let pm = self.list(PassManager::on(anchor))?;
            if !self.eat(')') {
                return self.err("缺少 `)`");
            }
            return Ok(pm);
        }
        self.pos = save;
        self.list(PassManager::new())
    }

    /// `元素 (',' 元素)*`，加进 `pm`
    fn list(&mut self, mut pm: PassManager) -> Result<PassManager, String> {
        self.ws();
        if self.pos == self.src.len() || self.src[self.pos..].starts_with(')') {
            return Ok(pm);
        }
        loop {
            let name = self.name()?.to_string();
            if self.eat('(') {
                let inner = self.list(PassManager::new())?;
                if !self.eat(')') {
                    return self.err("缺少 `)`");
                }
                pm = pm.nest(name, inner);
            } else {
                let mut opts = "";
                if self.eat('{') {
                    let Some(end) = self.src[self.pos..].find('}') else { return self.err("缺少 `}`") };
                    opts = &self.src[self.pos..self.pos + end];
                    self.pos += end + 1;
                }
                pm = add(pm, &name, opts)?;
            }
            if !self.eat(',') {
                return Ok(pm);
            }
        }
    }
}

/// 按名字建 pass 加进 `pm`；`opts` 是空格分隔的 `k=v`
fn add(pm: PassManager, name: &str, opts: &str) -> Result<PassManager, String> {
    let mut index_bits = 64;
    let mut region_simplify = RegionSimplify::default();
    let mut bare_ptr = false;
    for kv in opts.split_whitespace() {
        let (k, v) = kv.split_once('=').ok_or_else(|| format!("{name} 的选项 `{kv}` 应写成 k=v"))?;
        match (k, v) {
            ("index-bitwidth", v) => index_bits = v.parse().map_err(|_| format!("{name}：index-bitwidth = `{v}` 不是数"))?,
            ("use-bare-ptr-memref-call-conv", v) if name == "convert-func-to-llvm" => bare_ptr = v == "true" || v == "1",
            ("region-simplify", "normal") if name == "canonicalize" => region_simplify = RegionSimplify::Normal,
            ("region-simplify", "aggressive") if name == "canonicalize" => region_simplify = RegionSimplify::Aggressive,
            // 本来就是这个行为的选项
            ("approximate-log1p", "true") if name == "convert-math-to-llvm" => {}
            _ => return Err(format!("{name} 不认识选项 {k}={v}")),
        }
    }
    // MLIR 里 index-bitwidth = 0 表示按数据布局取（riscvc 只有 RV32）
    let types = LlvmTypes::new(if index_bits == 0 { 32 } else { index_bits });
    Ok(match name {
        "lower-affine" => pm.add(AffineToScf::new()),
        "convert-scf-to-cf" => pm.add(ScfToCf::new()),
        "convert-math-to-llvm" => pm.add(MathToLlvm::new(types)),
        "convert-math-to-libm" => pm.add(MathToLibm::new()),
        "expand-strided-metadata" => pm.add(ExpandStridedMetadata::new()),
        "finalize-memref-to-llvm" => pm.add(MemRefToLlvm::new(types)),
        "convert-arith-to-llvm" => pm.add(ArithToLlvm::new(types)),
        "convert-index-to-llvm" => pm.add(IndexToLlvm::new(types)),
        "convert-cf-to-llvm" => pm.add(CfToLlvm::new(types)),
        "convert-func-to-llvm" => pm.add(FuncToLlvm::new(types).bare_ptr_call_conv(bare_ptr)),
        "convert-ub-to-llvm" => pm.add(UbToLlvm::new(types)),
        "reconcile-unrealized-casts" => pm.add(ReconcileUnrealizedCasts::new()),
        "canonicalize" => pm.add(Canonicalize::new().region_simplify(region_simplify)),
        "cse" => pm.add(CommonSubexpressionElimination::new()),
        "dce" | "trivial-dce" => pm.add(TrivialDeadCodeElimination::new()),
        _ => return Err(format!("mliruno::pass 没有 pass `{name}`")),
    })
}
