//! 玄铁（T-Head）扩展：`XTHead*`，全在 custom-0（`0x0b`）上，默认不开。一个扩展一个文件、一个机器级方言（与插件语法
//! `plugin/syntax/xthead*.rs` 同一个方言）：每条指令一个 `#[mlir::op]` 结构体，寄存器是 `!riscv.x` / `!riscv.f`，汇编与
//! 机器码的格式写在 `asmfmt` / `mcfmt` 里（编码同 LLVM 的 `RISCVInstrInfoXTHead.td`），解释器里的语义是它的 [`XtExec`]。
//!
//! [`Xt<E>`] 把一个扩展的 op 表（[`XtTable`]）变成 [`Module`]：汇编、反汇编、执行、选指令全经这些 op（mliruno 的
//! `AsmParse` / `AsmPrint` / `MCParse` / `MCPrint`），没有另一份编码表。
//!
//! | 文件 | 内容 |
//! | --- | --- |
//! | `ba.rs` | `th.addsl` |
//! | `bb.rs` | `th.srri`、`th.ext(u)`、`th.ff0` / `th.ff1`、`th.rev`、`th.tstnbz` |
//! | `bs.rs` | `th.tst` |
//! | `cmo.rs` | `th.dcache.*` / `th.icache.*` / `th.l2cache.*` |
//! | `condmov.rs` | `th.mveqz` / `th.mvnez` |
//! | `fmemidx.rs` | `th.flrw` / `th.fsrw`（要 F） |
//! | `mac.rs` | `th.mula` / `th.muls` / `th.mulah` / `th.mulsh` |
//! | `memidx.rs` | 寄存器索引的读写、读写后 / 前改基址 |
//! | `mempair.rs` | `th.lwd` / `th.lwud` / `th.swd` |
//! | `sync.rs` | `th.sync*`、`th.sfence.vmas` |
pub mod ba;
pub mod bb;
pub mod bs;
pub mod cmo;
pub mod condmov;
pub mod fmemidx;
pub mod mac;
pub mod memidx;
pub mod mempair;
pub mod sync;

#[cfg(test)]
mod test_xthead;

use core::marker::PhantomData;

use mliruno::context::{Context, Op, ValueId};
use mliruno::format::dialects::riscv::{Fpr, Gpr};
use mliruno::format::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Dialect, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, Reg, SsaCfg};

use crate::codegen::Sel;
use crate::ext::{Args, Assemble, Disassemble, Emit, Exec, Module};
use crate::isa::Style;
use crate::sim::Stop;

/// 一条玄铁指令在解释器里的语义
pub trait XtExec {
    /// 执行（`ssa` 是读入这条时建的：寄存器 operand 的编号在值的类型上，见 [`x`] / [`fv`]）
    fn exec(&self, ssa: &SsaCfg<'_>, cx: &mut Exec<'_, '_>);
}

/// 玄铁扩展里的一条指令：机器级 op，IR、汇编、机器码都能读写，有语义
pub trait XtOp: for<'a> Op<'a> + for<'a> IRParse<'a> + IRPrint + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + XtExec + Send + Sync + 'static {}

impl<T> XtOp for T where T: for<'a> Op<'a> + for<'a> IRParse<'a> + IRPrint + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + XtExec + Send + Sync + 'static {}

/// 逐个看一张表里的 op（静态分派：每个 op 类型调一次）
pub trait Visit {
    /// 看 op `T`；返回 `true` 就不再往下看
    fn op<T: XtOp>(&mut self) -> bool;
}

/// 一个玄铁扩展的 op 表
pub trait XtTable {
    /// 扩展名（`-march` 的写法），也是方言名
    const NAME: &'static str;

    /// 依次把表里的 op 交给 `v`，直到它说停
    fn each<V: Visit>(v: &mut V);

    /// 把表里的 op（连同汇编、机器码读写）注册进方言 `d`（插件语法的方言，见 `plugin/syntax/`）
    fn register_ops<D: Dialect>(d: &mut D) {
        struct R<'d, D>(&'d mut D);
        impl<D: Dialect> Visit for R<'_, D> {
            fn op<T: XtOp>(&mut self) -> bool {
                self.0.register_op::<T>();
                self.0.register_asm::<T>();
                self.0.register_mc::<T>();
                false
            }
        }
        Self::each(&mut R(d));
    }
}

/// 结果寄存器的编号（`x0` 兜底：读入的指令总是物理寄存器）
fn n(r: Gpr) -> u8 {
    r.num.unwrap_or(0)
}

/// 浮点结果寄存器的编号
fn f(r: Fpr) -> u8 {
    r.num.unwrap_or(0)
}

/// 整数寄存器 operand `v` 的编号
fn x(ssa: &SsaCfg<'_>, v: ValueId) -> u8 {
    Gpr::try_from(ssa.value(v).ty()).ok().and_then(|g| g.num).unwrap_or(0)
}

/// 浮点寄存器 operand `v` 的编号
fn fv(ssa: &SsaCfg<'_>, v: ValueId) -> u8 {
    Fpr::try_from(ssa.value(v).ty()).ok().and_then(|g| g.num).unwrap_or(0)
}

/// 一条指令的字节读成 op `T`（不是它为 `None`）；`ssa` 收下它的寄存器值
fn decode<'a, T: XtOp>(ctx: &Context, ssa: &mut SsaCfg<'a>, bytes: &[u8]) -> Option<T> {
    let word = bytes.iter().take(8).rev().fold(0u64, |w, &b| w << 8 | u64::from(b));
    if !T::MATCH.iter().any(|&(mask, fixed)| word & mask == fixed) {
        return None;
    }
    let top = ssa.top();
    let mut p = McCursor::new(bytes, top);
    T::mc_parse(ctx, ssa, &mut p).ok().filter(|_| p.done())
}

/// 一条 op 的机器码
fn encode<T: MCPrint>(t: &T, ctx: &Context, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, String> {
    let mut out = McOut::new();
    t.mc_print(ctx, ssa, &mut out).map_err(|e| e.to_string())?;
    Ok(out.into_parts().0)
}

/// mliruno 打印的汇编（`助记符 操作数`，ABI 寄存器名、十进制）按 `style` 改写成「助记符\t操作数」
fn restyle(text: &str, style: Style) -> String {
    let Some((m, rest)) = text.split_once(' ') else { return String::from(text) };
    let mut out = String::from(m);
    out.push('\t');
    let mut tok = String::new();
    let flush = |tok: &mut String, out: &mut String| {
        if let Ok(v) = tok.parse::<i32>() {
            out.push_str(&style.imm(v));
        } else if let Some(r) = Gpr::from_asm(tok).and_then(|g| g.num) {
            out.push_str(&style.x(r));
        } else if let Some(r) = Fpr::from_asm(tok).and_then(|g| g.num) {
            out.push_str(&style.f(r));
        } else {
            out.push_str(tok);
        }
        tok.clear();
    };
    for c in rest.chars() {
        if matches!(c, ',' | ' ' | '(' | ')') {
            flush(&mut tok, &mut out);
            out.push(c);
        } else {
            tok.push(c);
        }
    }
    flush(&mut tok, &mut out);
    out
}

/// ⭐ 玄铁扩展 `E` 作为 [`Module`]：全经 `E` 表里的 op
pub struct Xt<E>(PhantomData<E>);

impl<E> Xt<E> {
    #[must_use]
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<E> Default for Xt<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: XtTable> Xt<E> {
    /// `mnemonic` 是表里某条的助记符
    #[must_use]
    pub fn knows_mnemonic(mnemonic: &str) -> bool {
        struct V<'m>(&'m str, bool);
        impl Visit for V<'_> {
            fn op<T: XtOp>(&mut self) -> bool {
                self.1 = T::MNEMONICS.contains(&self.0);
                self.1
            }
        }
        let mut v = V(mnemonic, false);
        E::each(&mut v);
        v.1
    }

    /// 表里各条的（固定位, 掩码）：随机字对拍用
    #[must_use]
    pub fn patterns() -> Vec<(u32, u32)> {
        struct V(Vec<(u32, u32)>);
        impl Visit for V {
            fn op<T: XtOp>(&mut self) -> bool {
                self.0.extend(T::MATCH.iter().map(|&(mask, fixed)| (fixed as u32, mask as u32)));
                false
            }
        }
        let mut v = V(Vec::new());
        E::each(&mut v);
        v.0
    }
}

impl<E: XtTable> Assemble for Xt<E> {
    fn knows(&self, mnemonic: &str) -> bool {
        Self::knows_mnemonic(mnemonic)
    }

    /// 助记符 + 操作数原文拼回一行，交给助记符对得上的 op 读、再编码
    fn assemble(&self, mnemonic: &str, args: &Args<'_>) -> Option<Result<Emit, String>> {
        struct V<'t> {
            m: &'t str,
            text: &'t str,
            out: Option<Result<Vec<u8>, String>>,
        }
        impl Visit for V<'_> {
            fn op<T: XtOp>(&mut self) -> bool {
                if !T::MNEMONICS.contains(&self.m) {
                    return false;
                }
                let ctx = Context::new();
                let mut ssa = SsaCfg::new();
                let top = ssa.top();
                let mut p = AsmCursor::new(self.text, top);
                let r = T::asm_parse(&ctx, &mut ssa, &mut p).and_then(|t| p.end_line().map(|()| t));
                match r {
                    Ok(t) => {
                        self.out = Some(encode(&t, &ctx, &ssa));
                        true
                    }
                    // 同助记符的下一个 op 再试；都不行就报最后一个错
                    Err(e) => {
                        self.out = Some(Err(e.to_string()));
                        false
                    }
                }
            }
        }
        let text = if args.raw.is_empty() { String::from(mnemonic) } else { format!("{mnemonic} {}", args.raw.join(", ")) };
        let mut v = V { m: mnemonic, text: &text, out: None };
        E::each(&mut v);
        v.out.map(|r| r.map(Emit::Bytes))
    }
}

impl<E: XtTable> Disassemble for Xt<E> {
    fn decode(&self, bytes: &[u8; 8]) -> Option<usize> {
        struct V<'b>(&'b [u8], bool);
        impl Visit for V<'_> {
            fn op<T: XtOp>(&mut self) -> bool {
                self.1 = decode::<T>(&Context::new(), &mut SsaCfg::new(), self.0).is_some();
                self.1
            }
        }
        let mut v = V(&bytes[..4], false);
        E::each(&mut v);
        v.1.then_some(4)
    }

    fn print(&self, bytes: &[u8], _pc: u64, style: Style) -> String {
        struct V<'b>(&'b [u8], Style, Option<String>);
        impl Visit for V<'_> {
            fn op<T: XtOp>(&mut self) -> bool {
                let ctx = Context::new();
                let mut ssa = SsaCfg::new();
                let Some(t) = decode::<T>(&ctx, &mut ssa, self.0) else { return false };
                self.2 = t.asm_print(&ctx, &ssa, &AsmPrinter::new()).ok().map(|s| restyle(&s, self.1));
                true
            }
        }
        let mut v = V(bytes, style, None);
        E::each(&mut v);
        v.2.unwrap_or_else(|| String::from("<unknown>"))
    }
}

impl<E: XtTable> Module for Xt<E> {
    fn name(&self) -> &str {
        E::NAME
    }

    fn execute(&mut self, cx: &mut Exec<'_, '_>, bytes: &[u8]) -> Result<(), Stop> {
        struct V<'b, 'c, 'x, 'd>(&'b [u8], &'c mut Exec<'x, 'd>, bool);
        impl Visit for V<'_, '_, '_, '_> {
            fn op<T: XtOp>(&mut self) -> bool {
                let ctx = Context::new();
                let mut ssa = SsaCfg::new();
                let Some(t) = decode::<T>(&ctx, &mut ssa, self.0) else { return false };
                t.exec(&ssa, self.1);
                self.2 = true;
                true
            }
        }
        let mut v = V(bytes, cx, false);
        E::each(&mut v);
        if v.2 {
            Ok(())
        } else {
            let mut w = [0; 4];
            w[..bytes.len().min(4)].copy_from_slice(&bytes[..bytes.len().min(4)]);
            Err(Stop::Trap(u32::from_le_bytes(w)))
        }
    }

    /// ⭐ `<扩展名>.<助记符>`（`xtheadsync.th.sync.i`、`xtheadcmo.th.dcache.cipa %a`）⇒ 这一条：
    /// 结果（有的话）是 rd，操作数依次是 rs1、rs2 …，全是整数寄存器、交给分配器。
    /// ⚠ 只管纯寄存器的格式：带立即数 / 浮点寄存器的发出来汇编器会报错（⛔ 静默编错）。
    fn select(&self, cx: &mut Sel<'_, '_>) -> Option<Result<(), String>> {
        let m = cx.name().strip_prefix(E::NAME)?.strip_prefix('.')?.to_owned();
        if !Self::knows_mnemonic(&m) {
            return None;
        }
        Some((|| {
            let uses = (0..cx.arity()).map(|k| cx.reg(k)).collect::<Result<Vec<_>, _>>()?;
            let def = cx.has_result().then(|| cx.temp(false));
            let slots = vec!["x{}"; def.iter().count() + uses.len()].join(", ");
            cx.emit(&if slots.is_empty() { m.clone() } else { format!("{m}\t{slots}") }, 4, def.as_slice(), &uses);
            if def.is_some() {
                cx.bind(def.as_slice());
            }
            Ok(())
        })())
    }
}

/// 对象安全的一面：内置目标按名字执行、列出编码模式（[`crate::feature::builtin::XTHEAD`]）
pub trait XtModule: Module + Sync {
    /// 执行一条（玄铁扩展没有状态）
    fn run(&self, cx: &mut Exec<'_, '_>, bytes: &[u8]) -> Result<(), Stop>;
    /// 各条的（固定位, 掩码）
    fn patterns(&self) -> Vec<(u32, u32)>;
}

impl<E: XtTable + Sync> XtModule for Xt<E> {
    fn run(&self, cx: &mut Exec<'_, '_>, bytes: &[u8]) -> Result<(), Stop> {
        Self::new().execute(cx, bytes)
    }

    fn patterns(&self) -> Vec<(u32, u32)> {
        Self::patterns()
    }
}
