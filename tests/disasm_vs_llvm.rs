//! 译码 + 打印 vs `llvm-objdump`（riscv32，-mattr 同开了的扩展）：随机字逐条比，别名与 no-aliases 两种风格。
//! 我们这边走 [`Disasm`]（内置扩展 + RV32I），同 `riscvc objdump`。
mod llvm;
use riscvc::ext::Disassembler;
use riscvc::feature::{builtin, Target};
use riscvc::isa::Style;

fn words(n: usize, target: &Target<'static>) -> Vec<u32> {
    // 目标里的全部指令（RV32I + 目标的扩展）
    let pats = target.patterns();
    let mut rng = llvm::Rng(0x1234_5678_9abc_def1);
    (0..n)
        .map(|i| {
            let r = rng.next() as u32;
            if i % 8 == 0 {
                (r | 3) & !(u32::from(r & 0x1c == 0x1c) << 2) // 纯随机，落在 32 位指令空间（低两位 11、bit 4:2 ≠ 111）：看拒收是否一致
            } else {
                let (bits, mask) = pats[(rng.next() % pats.len() as u64) as usize];
                bits | (r & !mask)
            }
        })
        .collect()
}

fn compare(style: Style, args: &[&str], target: &Target<'static>) {
    use object::write::{Object, StandardSection};
    let Some(llvm) = llvm::Llvm::locate() else { return };
    let words = words(200_000, target);
    let mut obj = Object::new(object::BinaryFormat::Elf, object::Architecture::Riscv32, object::Endianness::Little);
    let text = obj.section_id(StandardSection::Text);
    obj.append_section_data(text, &words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>(), 4);
    let dir = std::env::temp_dir().join(format!("riscvc-disasm-{}-{}-{}", std::process::id(), args.join(""), target.march()));
    std::fs::write(&dir, obj.write().unwrap()).unwrap();
    let mattr = format!("--mattr={}", target.mattr());
    let mut cmd = vec!["-d", "--no-show-raw-insn", mattr.as_str()];
    cmd.extend(args);
    cmd.push(dir.to_str().unwrap());
    let (out, _) = llvm.run("llvm-objdump", &cmd, "");
    std::fs::remove_file(&dir).ok();
    // ⚠ llvm-objdump 缺省就印十六进制立即数。每行「      地址: \t助记符\t操作数」；认不出的是 `<unknown>`
    let theirs: std::collections::HashMap<u64, String> = out
        .lines()
        .filter_map(|l| {
            let (addr, rest) = l.split_once(':')?;
            let addr = u64::from_str_radix(addr.trim(), 16).ok()?;
            let text = rest.trim().replace('\t', " ");
            let text = text.split(" <").next().unwrap().to_string(); // 去掉 `<符号+偏移>`
            Some((addr, text))
        })
        .collect();
    let (mut bad, mut shown) = (0, 0);
    for (i, &w) in words.iter().enumerate() {
        let pc = 4 * i as u64;
        // 一个字的反汇编：内置扩展先认，再 RV32I（同 objdump）
        let bytes = w.to_le_bytes();
        let ours = Disassembler::new().target(target.clone()).style(style).lines(&bytes, pc).next().map_or_else(String::new, |l| l.text.replace('\t', " "));
        let expect = theirs.get(&pc).cloned().unwrap_or_default();
        if ours != expect {
            bad += 1;
            if shown < 40 {
                shown += 1;
                eprintln!("{w:#010x}: riscvc {ours:?} ≠ llvm {expect:?}");
            }
        }
    }
    assert_eq!(bad, 0, "{bad} / {} 个字不一致", words.len());
}

#[test]
fn aliases() {
    compare(Style { hex: true, address: true, ..Style::default() }, &[], &Target::default());
}

#[test]
fn no_aliases() {
    compare(Style { no_aliases: true, hex: true, address: true, ..Style::default() }, &["-M", "no-aliases"], &Target::default());
}

#[test]
fn numeric_hex() {
    compare(Style { numeric: true, hex: true, address: true, ..Style::default() }, &["-M", "numeric"], &Target::default());
}

/// A：随机字取自缺省 + A 的指令（amo / lr / sc 的各种序，以及保留的 funct5、lr 的 rs2 ≠ 0 要被拒收）。
#[test]
fn a_aliases() {
    compare(Style { hex: true, address: true, ..Style::default() }, &[], &Target::default().with(&builtin::A));
}

#[test]
fn a_no_aliases() {
    compare(Style { no_aliases: true, hex: true, address: true, ..Style::default() }, &["-M", "no-aliases"], &Target::default().with(&builtin::A));
}

/// D：随机字取自缺省 + D 的指令（fmt = 01 的双精度、精确转换的舍入模式、保留的 rm 要被拒收）。
#[test]
fn d_aliases() {
    compare(Style { hex: true, address: true, ..Style::default() }, &[], &Target::default().with(&builtin::D));
}

#[test]
fn d_no_aliases() {
    compare(Style { no_aliases: true, hex: true, address: true, ..Style::default() }, &["-M", "no-aliases"], &Target::default().with(&builtin::D));
}

/// 缺省 + 十个玄铁模块（同 `as_vs_llvm`）：玄铁的译码、打印全经机器级方言的 op。
fn xthead() -> Target<'static> {
    Target::default().with_all(&[
        &builtin::XTHEADBA, &builtin::XTHEADBB, &builtin::XTHEADBS, &builtin::XTHEADCMO, &builtin::XTHEADCONDMOV,
        &builtin::XTHEADFMEMIDX, &builtin::XTHEADMAC, &builtin::XTHEADMEMIDX, &builtin::XTHEADMEMPAIR, &builtin::XTHEADSYNC,
    ])
}

#[test]
fn xthead_aliases() {
    compare(Style { hex: true, address: true, ..Style::default() }, &[], &xthead());
}

#[test]
fn xthead_numeric() {
    compare(Style { numeric: true, hex: true, address: true, ..Style::default() }, &["-M", "numeric"], &xthead());
}
