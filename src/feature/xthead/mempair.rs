//! `xtheadmempair`：`th.lwd` / `th.lwud` / `th.swd`（地址 = rs1 + imm·8；汇编末尾的 `3` 是常数，不编码）。每条一个机器级 op（汇编 / 机器码格式在 `asmfmt` / `mcfmt` 里），语义见各 op 的 [`XtExec`]。
//!
//! ⚠ 由脚本照编码表逐个写出：加指令就照样加一个 op，并在 [`XTheadMemPair`] 的表里列上。

use mliruno::context::ValueId;
use mliruno::format::dialects::riscv::Gpr;
use mliruno::format::{SsaCfg, UImm, mlir};

use super::{Visit, XtExec, XtTable, n, x};
use crate::ext::Exec;

/// `th.lwd`
#[mlir::op(
    "xtheadmempair.th_lwd",
    format = "$rs1 `,` $imm attr-dict `:` type($rs1) `->` type($rd) `,` type($rd2)",
    asmfmt = "`th.lwd` $rd `,` $rd2 `,` `(` $rs1 `)` `,` $imm `,` `3`",
    mcfmt = "11100 imm:2 rd2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLwd {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 第二个结果（rs2 的位置）
    #[dtype]
    pub rd2: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLwd {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        pair_load(c, n(self.rd), n(self.rd2), x(ssa, self.rs1), self.imm.0);
    }
}

/// `th.lwud`
#[mlir::op(
    "xtheadmempair.th_lwud",
    format = "$rs1 `,` $imm attr-dict `:` type($rs1) `->` type($rd) `,` type($rd2)",
    asmfmt = "`th.lwud` $rd `,` $rd2 `,` `(` $rs1 `)` `,` $imm `,` `3`",
    mcfmt = "11110 imm:2 rd2:5 rs1:5 100 rd:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThLwud {
    /// 结果 rd
    #[dtype]
    pub rd: Gpr,
    /// 第二个结果（rs2 的位置）
    #[dtype]
    pub rd2: Gpr,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThLwud {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        pair_load(c, n(self.rd), n(self.rd2), x(ssa, self.rs1), self.imm.0);
    }
}

/// `th.swd`
#[mlir::op(
    "xtheadmempair.th_swd",
    format = "$data `,` $data2 `,` $rs1 `,` $imm attr-dict `:` type($data) `,` type($data2) `,` type($rs1)",
    asmfmt = "`th.swd` $data `,` $data2 `,` `(` $rs1 `)` `,` $imm `,` `3`",
    mcfmt = "11100 imm:2 data2:5 rs1:5 101 data:5 0001011"
)]
#[derive(PartialEq)]
pub struct ThSwd {
    /// 要存的值（rd 的位置）
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 要存的第二个值（rs2 的位置）
    #[dtype(reg = Gpr)]
    pub data2: ValueId,
    /// 基址 / 源 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 移位量（rs2 左移）/ 偏移（× 8）
    pub imm: UImm<2>,
}

impl XtExec for ThSwd {
    fn exec(&self, ssa: &SsaCfg<'_>, c: &mut Exec<'_, '_>) {
        let at = c.x(x(ssa, self.rs1)).wrapping_add(self.imm.0 << 3);
        let (a, b) = (c.x(x(ssa, self.data)), c.x(x(ssa, self.data2)));
        c.store(at, &a.to_le_bytes());
        c.store(at.wrapping_add(4), &b.to_le_bytes());
    }
}

/// `xtheadmempair` 的 op 表
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct XTheadMemPair;

impl XtTable for XTheadMemPair {
    const NAME: &str = "xtheadmempair";

    fn each<V: Visit>(v: &mut V) {
        let _ = v.op::<ThLwd>()
            || v.op::<ThLwud>()
            || v.op::<ThSwd>();
    }
}

/// 从 `rs1 + imm·8` 读两个字到 `rd`、`rd2`
fn pair_load(c: &mut Exec<'_, '_>, rd: u8, rd2: u8, rs1: u8, imm: u32) {
    let at = c.x(rs1).wrapping_add(imm << 3);
    let (a, b) = (c.load(at, 4), c.load(at.wrapping_add(4), 4));
    c.set(rd, a);
    c.set(rd2, b);
}
