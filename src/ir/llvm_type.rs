//! `llvm` 方言类型的文字（`!llvm.struct<(i32, array<4 x f32>)>` 去掉 `!llvm.` 后的部分）⇒ 结构。
//! mliruno::format 把方言类型原样存成 `Type::Extended { name: "llvm.struct", body: "<…>" }`，这里读 body。

/// llvm 方言类型（及其中嵌着的内建类型）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum LlvmType {
    Void,
    Ptr,
    Int(u32),
    /// `f16` / `bf16` / `f32` / `f64` / `f128` …（原名）
    Float(String),
    Index,
    Array(u64, Box<LlvmType>),
    Vector(u32, Box<LlvmType>),
    /// `body` 为 `None`：只有名字（引用外层的具名结构体）
    Struct { name: Option<String>, opaque: bool, packed: bool, body: Option<Vec<LlvmType>> },
    Func { ret: Box<LlvmType>, params: Vec<LlvmType>, vararg: bool },
    /// `label` / `metadata` / `token` / `x86_amx` / `ppc_fp128` 之类：代码生成不认
    Other(String),
}

impl LlvmType {
    /// `mnemonic`（`struct`）与 body（`<…>`，可无）⇒ 类型
    pub(super) fn parse(mnemonic: &str, body: Option<&str>) -> Result<Self, String> {
        let text = format!("{mnemonic}{}", body.unwrap_or(""));
        let mut c = Cursor { s: &text, pos: 0 };
        let t = c.ty()?;
        c.ws();
        if c.pos != text.len() {
            return Err(format!("llvm 类型 `{text}` 后面有多余的内容"));
        }
        Ok(t)
    }
}

struct Cursor<'s> {
    s: &'s str,
    pos: usize,
}

impl Cursor<'_> {
    fn ws(&mut self) {
        let rest = &self.s[self.pos..];
        self.pos += rest.len() - rest.trim_start().len();
    }

    fn eat(&mut self, t: &str) -> bool {
        self.ws();
        if self.s[self.pos..].starts_with(t) {
            self.pos += t.len();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, t: &str) -> Result<(), String> {
        if self.eat(t) { Ok(()) } else { Err(self.bad(&format!("缺少 `{t}`"))) }
    }

    fn bad(&self, why: &str) -> String {
        format!("llvm 类型 `{}` 第 {} 个字符：{why}", self.s, self.pos + 1)
    }

    fn word(&mut self) -> &str {
        self.ws();
        let start = self.pos;
        let len = self.s[start..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(self.s.len() - start);
        self.pos += len;
        &self.s[start..self.pos]
    }

    fn number(&mut self) -> Result<u64, String> {
        self.ws();
        let start = self.pos;
        let len = self.s[start..].find(|c: char| !c.is_ascii_digit()).unwrap_or(self.s.len() - start);
        self.pos += len;
        self.s[start..self.pos].parse().map_err(|_| self.bad("应是数"))
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect("\"")?;
        let mut out = String::new();
        let mut it = self.s[self.pos..].char_indices();
        while let Some((i, c)) = it.next() {
            match c {
                '"' => {
                    self.pos += i + 1;
                    return Ok(out);
                }
                '\\' => {
                    if let Some((_, d)) = it.next() {
                        out.push(d);
                    }
                }
                c => out.push(c),
            }
        }
        Err(self.bad("字符串没有结束"))
    }

    fn ty(&mut self) -> Result<LlvmType, String> {
        self.ws();
        // 旧写法：内层也带 `!llvm.` 前缀
        if !self.eat("!llvm.") {
            self.eat("!");
        }
        let w = self.word().to_string();
        Ok(match w.as_str() {
            "void" => LlvmType::Void,
            "ptr" => {
                if self.eat("<") {
                    self.number()?;
                    self.expect(">")?;
                }
                LlvmType::Ptr
            }
            "index" => LlvmType::Index,
            "array" => {
                self.expect("<")?;
                let n = self.number()?;
                self.expect("x")?;
                let e = self.ty()?;
                self.expect(">")?;
                LlvmType::Array(n, Box::new(e))
            }
            "vector" => {
                // 内建写法 `vector<4xi32>`：数字与 `x` 连写
                self.expect("<")?;
                let n = u32::try_from(self.number()?).map_err(|_| self.bad("向量太长"))?;
                self.expect("x")?;
                let e = self.ty()?;
                self.expect(">")?;
                LlvmType::Vector(n, Box::new(e))
            }
            "vec" => {
                self.expect("<")?;
                let n = u32::try_from(self.number()?).map_err(|_| self.bad("向量太长"))?;
                self.expect("x")?;
                let e = self.ty()?;
                self.expect(">")?;
                LlvmType::Vector(n, Box::new(e))
            }
            "struct" => self.structure()?,
            "func" => {
                self.expect("<")?;
                let ret = self.ty()?;
                self.expect("(")?;
                let mut params = Vec::new();
                let mut vararg = false;
                if !self.eat(")") {
                    loop {
                        if self.eat("...") {
                            vararg = true;
                        } else {
                            params.push(self.ty()?);
                        }
                        if !self.eat(",") {
                            break;
                        }
                    }
                    self.expect(")")?;
                }
                self.expect(">")?;
                LlvmType::Func { ret: Box::new(ret), params, vararg }
            }
            "f16" | "bf16" | "f32" | "f64" | "f80" | "f128" | "tf32" => LlvmType::Float(w),
            w if w.len() > 1 && w.starts_with('i') && w[1..].bytes().all(|b| b.is_ascii_digit()) => LlvmType::Int(w[1..].parse().map_err(|_| self.bad("整数位宽"))?),
            "" => return Err(self.bad("应是类型")),
            _ => LlvmType::Other(w),
        })
    }

    /// `struct<…>` 的尖括号部分：`(…)`、`packed (…)`、`"名字", (…)`、`"名字", opaque`、`"名字"`
    fn structure(&mut self) -> Result<LlvmType, String> {
        self.expect("<")?;
        self.ws();
        let name = if self.s[self.pos..].starts_with('"') { Some(self.string()?) } else { None };
        if name.is_some() && !self.eat(",") {
            self.expect(">")?;
            return Ok(LlvmType::Struct { name, opaque: false, packed: false, body: None });
        }
        if self.eat("opaque") {
            self.expect(">")?;
            return Ok(LlvmType::Struct { name, opaque: true, packed: false, body: None });
        }
        let packed = self.eat("packed");
        self.expect("(")?;
        let mut body = Vec::new();
        if !self.eat(")") {
            loop {
                body.push(self.ty()?);
                if !self.eat(",") {
                    break;
                }
            }
            self.expect(")")?;
        }
        self.expect(">")?;
        Ok(LlvmType::Struct { name, opaque: false, packed, body: Some(body) })
    }
}
