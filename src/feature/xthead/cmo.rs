//! `xtheadcmo`：`th.dcache.*` / `th.icache.*` / `th.l2cache.*`（解释器里都是空操作）。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadCmo`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, mlir};

use super::{Visit, XtExec, XtTable};
use crate::ext::Exec;

/// `th.dcache.csw`
#[mlir::op(
    "xtheadcmo.th_dcache_csw",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.csw` $rs1",
    mcfmt = "000000100001 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCsw {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCsw {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.isw`
#[mlir::op(
    "xtheadcmo.th_dcache_isw",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.isw` $rs1",
    mcfmt = "000000100010 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheIsw {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheIsw {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.cisw`
#[mlir::op(
    "xtheadcmo.th_dcache_cisw",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.cisw` $rs1",
    mcfmt = "000000100011 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCisw {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCisw {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.cval1`
#[mlir::op(
    "xtheadcmo.th_dcache_cval1",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.cval1` $rs1",
    mcfmt = "000000100100 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCval1 {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCval1 {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.cva`
#[mlir::op(
    "xtheadcmo.th_dcache_cva",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.cva` $rs1",
    mcfmt = "000000100101 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCva {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCva {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.iva`
#[mlir::op(
    "xtheadcmo.th_dcache_iva",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.iva` $rs1",
    mcfmt = "000000100110 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheIva {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheIva {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.civa`
#[mlir::op(
    "xtheadcmo.th_dcache_civa",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.civa` $rs1",
    mcfmt = "000000100111 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCiva {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCiva {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.cpal1`
#[mlir::op(
    "xtheadcmo.th_dcache_cpal1",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.cpal1` $rs1",
    mcfmt = "000000101000 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCpal1 {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCpal1 {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.cpa`
#[mlir::op(
    "xtheadcmo.th_dcache_cpa",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.cpa` $rs1",
    mcfmt = "000000101001 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCpa {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCpa {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.ipa`
#[mlir::op(
    "xtheadcmo.th_dcache_ipa",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.ipa` $rs1",
    mcfmt = "000000101010 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheIpa {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheIpa {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.cipa`
#[mlir::op(
    "xtheadcmo.th_dcache_cipa",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.dcache.cipa` $rs1",
    mcfmt = "000000101011 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCipa {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThDcacheCipa {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.icache.iva`
#[mlir::op(
    "xtheadcmo.th_icache_iva",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.icache.iva` $rs1",
    mcfmt = "000000110000 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThIcacheIva {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThIcacheIva {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.icache.ipa`
#[mlir::op(
    "xtheadcmo.th_icache_ipa",
    format = "$rs1 attr-dict `:` type($rs1)",
    asmfmt = "`th.icache.ipa` $rs1",
    mcfmt = "000000111000 rs1:5 000 00000 0001011"
)]
#[derive(PartialEq)]
pub struct ThIcacheIpa {
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

impl XtExec for ThIcacheIpa {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.call`
#[mlir::op(
    "xtheadcmo.th_dcache_call",
    format = "attr-dict",
    asmfmt = "`th.dcache.call`",
    mcfmt = "00000000000100000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCall {
}

impl XtExec for ThDcacheCall {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.iall`
#[mlir::op(
    "xtheadcmo.th_dcache_iall",
    format = "attr-dict",
    asmfmt = "`th.dcache.iall`",
    mcfmt = "00000000001000000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheIall {
}

impl XtExec for ThDcacheIall {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.dcache.ciall`
#[mlir::op(
    "xtheadcmo.th_dcache_ciall",
    format = "attr-dict",
    asmfmt = "`th.dcache.ciall`",
    mcfmt = "00000000001100000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThDcacheCiall {
}

impl XtExec for ThDcacheCiall {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.icache.iall`
#[mlir::op(
    "xtheadcmo.th_icache_iall",
    format = "attr-dict",
    asmfmt = "`th.icache.iall`",
    mcfmt = "00000001000000000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThIcacheIall {
}

impl XtExec for ThIcacheIall {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.icache.ialls`
#[mlir::op(
    "xtheadcmo.th_icache_ialls",
    format = "attr-dict",
    asmfmt = "`th.icache.ialls`",
    mcfmt = "00000001000100000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThIcacheIalls {
}

impl XtExec for ThIcacheIalls {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.l2cache.call`
#[mlir::op(
    "xtheadcmo.th_l2cache_call",
    format = "attr-dict",
    asmfmt = "`th.l2cache.call`",
    mcfmt = "00000001010100000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThL2cacheCall {
}

impl XtExec for ThL2cacheCall {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.l2cache.iall`
#[mlir::op(
    "xtheadcmo.th_l2cache_iall",
    format = "attr-dict",
    asmfmt = "`th.l2cache.iall`",
    mcfmt = "00000001011000000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThL2cacheIall {
}

impl XtExec for ThL2cacheIall {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `th.l2cache.ciall`
#[mlir::op(
    "xtheadcmo.th_l2cache_ciall",
    format = "attr-dict",
    asmfmt = "`th.l2cache.ciall`",
    mcfmt = "00000001011100000000000000001011"
)]
#[derive(PartialEq)]
pub struct ThL2cacheCiall {
}

impl XtExec for ThL2cacheCiall {
    fn exec(&self, _: &SsaCfg<'_>, _: &mut Exec<'_, '_>) {}
}

/// `xtheadcmo` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadCmo;

impl XtTable for XTheadCmo {
    const NAME: &str = "xtheadcmo";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThDcacheCsw>()
            || v.op::<ThDcacheIsw>()
            || v.op::<ThDcacheCisw>()
            || v.op::<ThDcacheCval1>()
            || v.op::<ThDcacheCva>()
            || v.op::<ThDcacheIva>()
            || v.op::<ThDcacheCiva>()
            || v.op::<ThDcacheCpal1>()
            || v.op::<ThDcacheCpa>()
            || v.op::<ThDcacheIpa>()
            || v.op::<ThDcacheCipa>()
            || v.op::<ThIcacheIva>()
            || v.op::<ThIcacheIpa>()
            || v.op::<ThDcacheCall>()
            || v.op::<ThDcacheIall>()
            || v.op::<ThDcacheCiall>()
            || v.op::<ThIcacheIall>()
            || v.op::<ThIcacheIalls>()
            || v.op::<ThL2cacheCall>()
            || v.op::<ThL2cacheIall>()
            || v.op::<ThL2cacheCiall>();
    }
}
