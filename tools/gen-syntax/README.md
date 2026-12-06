# gen-syntax

按内置扩展的指令表重写 `src/plugin/syntax/*.rs`：每个扩展一个 mlirformat 方言，每个助记符（及参数全是整数寄存器的伪指令）一个 `#[mlir::op]` 结构体。

表里加了指令、或加了新的内置扩展（同时在 `src/main.rs` 的 `main` 与 `gen_syntax.py` 的 `paths` 里登记）后：

```bash
cd tools/gen-syntax
cargo run -q > names.tsv
python3 gen_syntax.py names.tsv ../../src/plugin/syntax
```

新扩展还要在 `src/plugin/syntax/mod.rs` 里加 `mod`。
