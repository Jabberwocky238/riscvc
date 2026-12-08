//! `xtheadmemidx`：寄存器索引的读写（`th.lr*` / `th.sr*`，`u` 的只用索引低 32 位）、读写后 / 前改基址（`th.l*ia` / `th.l*ib` …）。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadMemIdx`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, UImm, mlir};

use super::{Visit, XtExec, XtTable, n, x};
use crate::ext::Exec;

/// `th.lbia`
#[mlir::op(
    "xtheadmemidx.th_lbia",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lbia` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00011 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLbia {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLbia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 1, true, false);
    }
}

/// `th.lbib`
#[mlir::op(
    "xtheadmemidx.th_lbib",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lbib` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00001 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLbib {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLbib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 1, true, true);
    }
}

/// `th.lbuia`
#[mlir::op(
    "xtheadmemidx.th_lbuia",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lbuia` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "10011 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLbuia {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLbuia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 1, false, false);
    }
}

/// `th.lbuib`
#[mlir::op(
    "xtheadmemidx.th_lbuib",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lbuib` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "10001 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLbuib {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLbuib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 1, false, true);
    }
}

/// `th.lhia`
#[mlir::op(
    "xtheadmemidx.th_lhia",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lhia` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00111 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLhia {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLhia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 2, true, false);
    }
}

/// `th.lhib`
#[mlir::op(
    "xtheadmemidx.th_lhib",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lhib` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00101 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLhib {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLhib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 2, true, true);
    }
}

/// `th.lhuia`
#[mlir::op(
    "xtheadmemidx.th_lhuia",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lhuia` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "10111 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLhuia {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLhuia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 2, false, false);
    }
}

/// `th.lhuib`
#[mlir::op(
    "xtheadmemidx.th_lhuib",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lhuib` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "10101 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLhuib {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLhuib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 2, false, true);
    }
}

/// `th.lwia`
#[mlir::op(
    "xtheadmemidx.th_lwia",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lwia` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "01011 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLwia {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLwia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 4, true, false);
    }
}

/// `th.lwib`
#[mlir::op(
    "xtheadmemidx.th_lwib",
    format = "$rs1 `,` $off `,` $sh attr-dict `:` type($rs1) `->` type($rd) `,` type($rs1_wb)",
    asmfmt = "`th.lwib` $rd `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "01001 sh:2 off:5 {rs1, rs1_wb}:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLwib {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThLwib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_upd(c, n(self.rd), x(ssa, self.rs1), self.off, self.sh.0, 4, true, true);
    }
}

/// `th.sbia`
#[mlir::op(
    "xtheadmemidx.th_sbia",
    format = "$data `,` $rs1 `,` $off `,` $sh attr-dict `:` type($data) `,` type($rs1) `->` type($rs1_wb)",
    asmfmt = "`th.sbia` $data `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00011 sh:2 off:5 {rs1, rs1_wb}:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSbia {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThSbia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_upd(c, x(ssa, self.data), x(ssa, self.rs1), self.off, self.sh.0, 1, false);
    }
}

/// `th.sbib`
#[mlir::op(
    "xtheadmemidx.th_sbib",
    format = "$data `,` $rs1 `,` $off `,` $sh attr-dict `:` type($data) `,` type($rs1) `->` type($rs1_wb)",
    asmfmt = "`th.sbib` $data `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00001 sh:2 off:5 {rs1, rs1_wb}:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSbib {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThSbib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_upd(c, x(ssa, self.data), x(ssa, self.rs1), self.off, self.sh.0, 1, true);
    }
}

/// `th.shia`
#[mlir::op(
    "xtheadmemidx.th_shia",
    format = "$data `,` $rs1 `,` $off `,` $sh attr-dict `:` type($data) `,` type($rs1) `->` type($rs1_wb)",
    asmfmt = "`th.shia` $data `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00111 sh:2 off:5 {rs1, rs1_wb}:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThShia {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThShia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_upd(c, x(ssa, self.data), x(ssa, self.rs1), self.off, self.sh.0, 2, false);
    }
}

/// `th.shib`
#[mlir::op(
    "xtheadmemidx.th_shib",
    format = "$data `,` $rs1 `,` $off `,` $sh attr-dict `:` type($data) `,` type($rs1) `->` type($rs1_wb)",
    asmfmt = "`th.shib` $data `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "00101 sh:2 off:5 {rs1, rs1_wb}:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThShib {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThShib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_upd(c, x(ssa, self.data), x(ssa, self.rs1), self.off, self.sh.0, 2, true);
    }
}

/// `th.swia`
#[mlir::op(
    "xtheadmemidx.th_swia",
    format = "$data `,` $rs1 `,` $off `,` $sh attr-dict `:` type($data) `,` type($rs1) `->` type($rs1_wb)",
    asmfmt = "`th.swia` $data `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "01011 sh:2 off:5 {rs1, rs1_wb}:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSwia {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThSwia {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_upd(c, x(ssa, self.data), x(ssa, self.rs1), self.off, self.sh.0, 4, false);
    }
}

/// `th.swib`
#[mlir::op(
    "xtheadmemidx.th_swib",
    format = "$data `,` $rs1 `,` $off `,` $sh attr-dict `:` type($data) `,` type($rs1) `->` type($rs1_wb)",
    asmfmt = "`th.swib` $data `,` `(` $rs1 `)` `,` $off `,` $sh",
    mcfmt = "01001 sh:2 off:5 {rs1, rs1_wb}:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSwib {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 改过的基址（与 rs1 同一个寄存器）
    #[dtype]
    pub rs1_wb: Gpr,
    /// 5 位有符号偏移（再左移 `sh`）
    pub off: i8,
    /// 偏移的左移量
    pub sh: UImm<2>,
}

impl XtExec for ThSwib {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_upd(c, x(ssa, self.data), x(ssa, self.rs1), self.off, self.sh.0, 4, true);
    }
}

/// `th.lrb`
#[mlir::op(
    "xtheadmemidx.th_lrb",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lrb` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00000 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLrb {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLrb {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 1, true);
    }
}

/// `th.lrbu`
#[mlir::op(
    "xtheadmemidx.th_lrbu",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lrbu` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "10000 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLrbu {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLrbu {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 1, false);
    }
}

/// `th.lurb`
#[mlir::op(
    "xtheadmemidx.th_lurb",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lurb` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00010 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLurb {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLurb {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 1, true);
    }
}

/// `th.lurbu`
#[mlir::op(
    "xtheadmemidx.th_lurbu",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lurbu` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "10010 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLurbu {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLurbu {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 1, false);
    }
}

/// `th.lrh`
#[mlir::op(
    "xtheadmemidx.th_lrh",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lrh` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00100 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLrh {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLrh {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 2, true);
    }
}

/// `th.lrhu`
#[mlir::op(
    "xtheadmemidx.th_lrhu",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lrhu` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "10100 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLrhu {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLrhu {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 2, false);
    }
}

/// `th.lurh`
#[mlir::op(
    "xtheadmemidx.th_lurh",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lurh` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00110 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLurh {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLurh {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 2, true);
    }
}

/// `th.lurhu`
#[mlir::op(
    "xtheadmemidx.th_lurhu",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lurhu` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "10110 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLurhu {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLurhu {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 2, false);
    }
}

/// `th.lrw`
#[mlir::op(
    "xtheadmemidx.th_lrw",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lrw` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "01000 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLrw {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLrw {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 4, true);
    }
}

/// `th.lurw`
#[mlir::op(
    "xtheadmemidx.th_lurw",
    format = "$rs1 `,` $rs2 `,` $imm attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`th.lurw` $rd `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "01010 imm:2 rs2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLurw {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLurw {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        load_idx(c, n(self.rd), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 4, true);
    }
}

/// `th.srb`
#[mlir::op(
    "xtheadmemidx.th_srb",
    format = "$data `,` $rs1 `,` $rs2 `,` $imm attr-dict `:` type($data) `,` type($rs1) `,` type($rs2)",
    asmfmt = "`th.srb` $data `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00000 imm:2 rs2:5 rs1:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSrb {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThSrb {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_idx(c, x(ssa, self.data), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 1);
    }
}

/// `th.surb`
#[mlir::op(
    "xtheadmemidx.th_surb",
    format = "$data `,` $rs1 `,` $rs2 `,` $imm attr-dict `:` type($data) `,` type($rs1) `,` type($rs2)",
    asmfmt = "`th.surb` $data `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00010 imm:2 rs2:5 rs1:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSurb {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThSurb {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_idx(c, x(ssa, self.data), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 1);
    }
}

/// `th.srh`
#[mlir::op(
    "xtheadmemidx.th_srh",
    format = "$data `,` $rs1 `,` $rs2 `,` $imm attr-dict `:` type($data) `,` type($rs1) `,` type($rs2)",
    asmfmt = "`th.srh` $data `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00100 imm:2 rs2:5 rs1:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSrh {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThSrh {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_idx(c, x(ssa, self.data), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 2);
    }
}

/// `th.surh`
#[mlir::op(
    "xtheadmemidx.th_surh",
    format = "$data `,` $rs1 `,` $rs2 `,` $imm attr-dict `:` type($data) `,` type($rs1) `,` type($rs2)",
    asmfmt = "`th.surh` $data `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "00110 imm:2 rs2:5 rs1:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSurh {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThSurh {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_idx(c, x(ssa, self.data), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 2);
    }
}

/// `th.srw`
#[mlir::op(
    "xtheadmemidx.th_srw",
    format = "$data `,` $rs1 `,` $rs2 `,` $imm attr-dict `:` type($data) `,` type($rs1) `,` type($rs2)",
    asmfmt = "`th.srw` $data `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "01000 imm:2 rs2:5 rs1:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSrw {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThSrw {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_idx(c, x(ssa, self.data), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 4);
    }
}

/// `th.surw`
#[mlir::op(
    "xtheadmemidx.th_surw",
    format = "$data `,` $rs1 `,` $rs2 `,` $imm attr-dict `:` type($data) `,` type($rs1) `,` type($rs2)",
    asmfmt = "`th.surw` $data `,` $rs1 `,` $rs2 `,` $imm",
    mcfmt = "01010 imm:2 rs2:5 rs1:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSurw {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源 / 索引 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThSurw {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        store_idx(c, x(ssa, self.data), x(ssa, self.rs1), x(ssa, self.rs2), self.imm.0, 4);
    }
}

/// `xtheadmemidx` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadMemIdx;

impl XtTable for XTheadMemIdx {
    const NAME: &str = "xtheadmemidx";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThLbia>()
            || v.op::<ThLbib>()
            || v.op::<ThLbuia>()
            || v.op::<ThLbuib>()
            || v.op::<ThLhia>()
            || v.op::<ThLhib>()
            || v.op::<ThLhuia>()
            || v.op::<ThLhuib>()
            || v.op::<ThLwia>()
            || v.op::<ThLwib>()
            || v.op::<ThSbia>()
            || v.op::<ThSbib>()
            || v.op::<ThShia>()
            || v.op::<ThShib>()
            || v.op::<ThSwia>()
            || v.op::<ThSwib>()
            || v.op::<ThLrb>()
            || v.op::<ThLrbu>()
            || v.op::<ThLurb>()
            || v.op::<ThLurbu>()
            || v.op::<ThLrh>()
            || v.op::<ThLrhu>()
            || v.op::<ThLurh>()
            || v.op::<ThLurhu>()
            || v.op::<ThLrw>()
            || v.op::<ThLurw>()
            || v.op::<ThSrb>()
            || v.op::<ThSurb>()
            || v.op::<ThSrh>()
            || v.op::<ThSurh>()
            || v.op::<ThSrw>()
            || v.op::<ThSurw>();
    }
}

/// 读出的 `n` 字节扩展到 32 位
fn extend(v: u32, n: usize, signed: bool) -> u32 {
    match (n, signed) {
        (1, true) => (v as u8 as i8 as i32).cast_unsigned(),
        (2, true) => (v as u16 as i16 as i32).cast_unsigned(),
        _ => v,
    }
}

/// 读后（`before` 为假）/ 读前改基址：基址 += `off << sh`
#[allow(clippy::too_many_arguments)]
fn load_upd(c: &mut Exec<'_, '_>, rd: u8, rs1: u8, off: i8, sh: u32, n: usize, signed: bool, before: bool) {
    let base = c.x(rs1);
    let next = base.wrapping_add((i32::from(off) << sh).cast_unsigned());
    let v = c.load(if before { next } else { base }, n);
    c.set(rs1, next);
    c.set(rd, extend(v, n, signed));
}

/// 写后 / 写前改基址
fn store_upd(c: &mut Exec<'_, '_>, data: u8, rs1: u8, off: i8, sh: u32, n: usize, before: bool) {
    let base = c.x(rs1);
    let next = base.wrapping_add((i32::from(off) << sh).cast_unsigned());
    let v = c.x(data);
    c.store(if before { next } else { base }, &v.to_le_bytes()[..n]);
    c.set(rs1, next);
}

/// 读 `rs1 + (rs2 << sh)`
fn load_idx(c: &mut Exec<'_, '_>, rd: u8, rs1: u8, rs2: u8, sh: u32, n: usize, signed: bool) {
    let v = c.load(c.x(rs1).wrapping_add(c.x(rs2) << sh), n);
    c.set(rd, extend(v, n, signed));
}

/// 写 `rs1 + (rs2 << sh)`
fn store_idx(c: &mut Exec<'_, '_>, data: u8, rs1: u8, rs2: u8, sh: u32, n: usize) {
    let v = c.x(data);
    c.store(c.x(rs1).wrapping_add(c.x(rs2) << sh), &v.to_le_bytes()[..n]);
}
