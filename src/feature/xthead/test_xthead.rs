//! 玄铁扩展经机器级 op 的汇编 ⇄ 机器码往返（参考编码来自 llvm-mc，同 `tests/fixtures/mc-xthead`）与解释器语义。

use super::ba::XTheadBa;
use super::bb::XTheadBb;
use super::mac::XTheadMac;
use super::memidx::XTheadMemIdx;
use super::mempair::XTheadMemPair;
use super::sync::XTheadSync;
use super::{Xt, XtTable};
use crate::ext::{Args, Assemble, Disassemble, Emit, Exec, Module, Operand};
use crate::isa::Style;
use crate::sim::Cpu;

/// 汇编一行（操作数按 `, ` 切成原文；解析好的操作数模块用不到，给空的）
fn asm<E: XtTable>(line: &str) -> Result<Vec<u8>, String> {
    let (m, rest) = line.split_once(' ').unwrap_or((line, ""));
    let raw: Vec<&str> = if rest.is_empty() { Vec::new() } else { rest.split(", ").collect() };
    let ops: Vec<Operand> = Vec::new();
    match Xt::<E>::new().assemble(m, &Args { ops: &ops, raw: &raw }) {
        Some(Ok(Emit::Bytes(b))) => Ok(b),
        Some(Ok(e)) => Err(format!("{e:?}")),
        Some(Err(e)) => Err(e),
        None => Err(String::from("不认识")),
    }
}

/// 每项（汇编，机器码字）：汇编编成该字，该字反汇编回同一行（助记符后是制表符）
fn round<E: XtTable>(cases: &[(&str, u32)]) {
    let m = Xt::<E>::new();
    for &(line, word) in cases {
        let bytes = word.to_le_bytes();
        assert_eq!(asm::<E>(line).unwrap_or_else(|e| panic!("`{line}`：{e}")), bytes, "`{line}` 的编码");
        let mut w = [0; 8];
        w[..4].copy_from_slice(&bytes);
        assert_eq!(m.decode(&w), Some(4), "{word:#010x} 认得");
        assert_eq!(m.print(&bytes, 0, Style::default()), line.replacen(' ', "\t", 1), "{word:#010x} 的汇编");
    }
}

#[test]
fn encodings() {
    round::<XTheadBa>(&[("th.addsl a0, a1, a2, 3", 0x06C5_950B)]);
    round::<XTheadBb>(&[("th.ext a0, a1, 31, 0", 0x7C05_A50B), ("th.extu a0, a1, 5, 2", 0x1425_B50B), ("th.ff1 a0, a1", 0x8605_950B), ("th.srri a0, a1, 5", 0x1055_950B)]);
    round::<XTheadMac>(&[("th.mula a0, a1, a2", 0x20C5_950B)]);
    round::<XTheadMemIdx>(&[("th.lwia a0, (a1), 5, 2", 0x5C55_C50B), ("th.lbib a0, (a1), -16, 0", 0x0905_C50B), ("th.swia a0, (a1), 1, 0", 0x5815_D50B), ("th.lrb a0, a1, a2, 0", 0x00C5_C50B)]);
    round::<XTheadMemPair>(&[("th.lwd a0, a2, (a1), 1, 3", 0xE2C5_C50B), ("th.swd a0, a2, (a1), 0, 3", 0xE0C5_D50B)]);
    round::<XTheadSync>(&[("th.sync", 0x0180_000B), ("th.sfence.vmas a0, a1", 0x04B5_000B)]);
}

#[test]
fn rejects() {
    // msb、lsb 在 RV32 上要 < 32；偏移是 5 位有符号数
    assert!(asm::<XTheadBb>("th.ext a0, a1, 32, 0").is_err());
    assert!(asm::<XTheadMemIdx>("th.lwia a0, (a1), 16, 0").is_err());
    assert!(asm::<XTheadMemPair>("th.lwd a0, a2, (a1), 1, 4").is_err());
    // msb 的高位不是 0 的字不认
    let w = 0x8005_A50Bu32.to_le_bytes();
    assert_eq!(Xt::<XTheadBb>::new().decode(&[w[0], w[1], w[2], w[3], 0, 0, 0, 0]), None);
    // 数字风格
    let s = Style { numeric: true, hex: true, ..Style::default() };
    assert_eq!(Xt::<XTheadBa>::new().print(&0x06C5_950Bu32.to_le_bytes(), 0, s), "th.addsl\tx10, x11, x12, 0x3");
}

/// 跑一条（`line` 汇编出来）
fn run<E: XtTable>(cpu: &mut Cpu, line: &str) {
    let bytes = asm::<E>(line).unwrap();
    let mut devs = [];
    let mut cx = Exec::new(cpu, &mut devs);
    Xt::<E>::new().execute(&mut cx, &bytes).unwrap();
}

#[test]
fn semantics() {
    let mut cpu = Cpu::default();
    cpu.x[11] = 100;
    cpu.x[12] = 3;
    run::<XTheadBa>(&mut cpu, "th.addsl a0, a1, a2, 2");
    assert_eq!(cpu.x[10], 112);
    cpu.x[10] = 1;
    run::<XTheadMac>(&mut cpu, "th.mula a0, a1, a2");
    assert_eq!(cpu.x[10], 301);
    cpu.x[11] = 0xF0F0_1234;
    run::<XTheadBb>(&mut cpu, "th.extu a0, a1, 31, 28");
    assert_eq!(cpu.x[10], 0xF);
    run::<XTheadBb>(&mut cpu, "th.ext a0, a1, 31, 28");
    assert_eq!(cpu.x[10], u32::MAX);
    // 读后改基址
    cpu.x[11] = 0x1000;
    cpu.mem.write(0x1000, &0xDEAD_BEEFu32.to_le_bytes());
    run::<XTheadMemIdx>(&mut cpu, "th.lwia a0, (a1), 2, 1");
    assert_eq!((cpu.x[10], cpu.x[11]), (0xDEAD_BEEF, 0x1004));
    // 一对
    cpu.x[11] = 0x2000;
    cpu.x[10] = 7;
    cpu.x[12] = 9;
    run::<XTheadMemPair>(&mut cpu, "th.swd a0, a2, (a1), 1, 3");
    cpu.x[10] = 0;
    cpu.x[12] = 0;
    run::<XTheadMemPair>(&mut cpu, "th.lwd a0, a2, (a1), 1, 3");
    assert_eq!((cpu.x[10], cpu.x[12]), (7, 9));
}
