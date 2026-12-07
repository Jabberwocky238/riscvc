//! memref 的端到端对拍（`tests/fixtures/memref/*.mlir`：无秩 memref、地址空间、`llvm.emit_c_interface`）：
//! 同一份高层方言，riscvc 按 [`riscvc::plugin::LOWERING`] 经 mliruno::pass 下降、编成 RV32；对照是 mlir-opt 跑同一条
//! 流水线、`mlir-translate --mlir-to-llvmir`、llc（riscv32，+m,+f,+zicsr，ilp32f）。两边链成镜像，在解释器里按
//! 函数对拍（[`llvm::call`]：标量签名的全局函数，含 C 包装函数）。
//!
//! 对照工具：mlir-opt / mlir-translate 在 `RISCVC_MLIR_BIN`（缺省 `../llvm-project/build-mlir/bin`），llc 在
//! `RISCVC_LLVM_BIN`（同 [`llvm::Llvm::locate`]）；缺哪个就 SKIP、测试照过。
mod llvm;
use llvm::call::{Domain, Image, Lib, Pair, Sig};
use llvm::Rng;
use riscvc::plugin::{Registry, LOWERING};
use std::path::{Path, PathBuf};
use std::process::Command;

/// 跑一个对照工具，失败带上 stderr。
fn tool(bin: &Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new(bin).args(args).output().map_err(|e| format!("{}：{e}", bin.display()))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("{} 失败：{}", bin.display(), String::from_utf8_lossy(&out.stderr)))
    }
}

/// 对照：mlir-opt（同一条流水线）⇒ mlir-translate ⇒ llc 的目标文件。
fn theirs(mlir: &Path, llvm: &Path, src: &Path, tmp: &Path) -> Result<Vec<u8>, String> {
    let name = src.file_stem().unwrap().to_string_lossy();
    let (lowered, ll, obj) = (tmp.join(format!("{name}.llvm.mlir")), tmp.join(format!("{name}.ll")), tmp.join(format!("{name}.o")));
    let pipeline = format!("--pass-pipeline={LOWERING}");
    tool(&mlir.join("mlir-opt"), &[src.to_str().unwrap(), &pipeline, "-o", lowered.to_str().unwrap()])?;
    tool(&mlir.join("mlir-translate"), &["--mlir-to-llvmir", lowered.to_str().unwrap(), "-o", ll.to_str().unwrap()])?;
    tool(&llvm.join("llc"), &["-mtriple=riscv32", "-mattr=+m,+f,+zicsr,-relax", "-target-abi=ilp32f", "-filetype=obj", ll.to_str().unwrap(), "-o", obj.to_str().unwrap()])?;
    std::fs::read(&obj).map_err(|e| e.to_string())
}

#[test]
fn memref_fixtures() {
    let Some(llvm) = llvm::Llvm::locate() else { return };
    let mlir = std::env::var_os("RISCVC_MLIR_BIN").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../llvm-project/build-mlir/bin")));
    if !mlir.join("mlir-opt").is_file() || !mlir.join("mlir-translate").is_file() {
        eprintln!("SKIP：没有 mlir-opt / mlir-translate（{}）", mlir.display());
        return;
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/memref");
    let tmp = std::env::temp_dir().join(format!("riscvc-memref-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let mut srcs: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "mlir")).collect();
    srcs.sort();
    let lib = Lib::load();
    let reg = Registry::default();
    let mut fails = Vec::new();
    for src in &srcs {
        let key = src.file_stem().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(src).unwrap();
        let ours = reg
            .parse(&text)
            .map_err(|e| e.to_string())
            .and_then(|mut m| {
                reg.run(&mut m, &riscvc::opt::DEFAULT_PIPELINE).map_err(|e| e.to_string())?;
                let obj = m.compile().map_err(|e| e.to_string()).and_then(|asm| riscvc::asm::Assembler::new().assemble(&asm).map_err(|e| format!("汇编：{e}")))?;
                Ok((m, obj))
            });
        let (m, ours) = match ours {
            Ok(x) => x,
            Err(e) => {
                fails.push(format!("{key}：riscvc {e}"));
                continue;
            }
        };
        let theirs = match theirs(&mlir, llvm.bin(), src, &tmp) {
            Ok(o) => o,
            Err(e) => {
                fails.push(format!("{key}：对照 {e}"));
                continue;
            }
        };
        let (a, b) = match (Image::link(&lib, &key, &ours), Image::link(&lib, &key, &theirs)) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(e), _) | (_, Err(e)) => {
                fails.push(format!("{key}：{e}"));
                continue;
            }
        };
        let pair = Pair::new(&a, &b);
        let mut entries = 0;
        for f in m.functions.iter().filter(|f| !f.blocks.is_empty()) {
            let Some(sig) = Sig::of(&m, f) else { continue };
            let mut rng = Rng(0x5eed ^ f.name.bytes().fold(0u64, |h, c| h.wrapping_mul(31).wrapping_add(u64::from(c))));
            match pair.compare(&sig, &mut rng, 32, Domain::Any) {
                Ok(n) => {
                    eprintln!("{key}/{}：{n} 次一致", f.name);
                    if f.name.starts_with("entry_") && n > 0 {
                        entries += 1;
                    }
                }
                Err(e) => fails.push(format!("{key}/{}：{e}", f.name)),
            }
        }
        // 每份的 entry_* 是只收标量、自己搭 memref 的入口：一定要真比到
        if entries == 0 {
            fails.push(format!("{key}：entry_* 一次都没比到"));
        }
    }
    std::fs::remove_dir_all(&tmp).ok();
    assert!(fails.is_empty(), "{} 处不同：\n{}", fails.len(), fails.join("\n"));
}
