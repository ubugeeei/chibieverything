# 第 3 章: C コンパイラ -- chibicc

## 概要

この章では、C 言語のサブセットを RISC-V（RV32I）のアセンブリに変換するコンパイラを Rust で実装します。コンパイラの 3 つの主要フェーズ -- 字句解析（Lexer）・構文解析（Parser）・コード生成（Codegen）-- をそれぞれ独立したモジュールとして構築します。

学ぶこと:

- コンパイラの 3 段階パイプライン（字句解析 -> 構文解析 -> コード生成）
- 字句解析器（トークナイザ）の実装
- 再帰下降パーサによる構文解析と AST の構築
- AST から RISC-V アセンブリへのコード生成

完成すると `int main() { return 42; }` が以下のアセンブリに変換されます。

```asm
  .globl main
main:
  li a0, 42
  ret
```

## 背景知識

### コンパイラの 3 段階パイプライン

コンパイラは、人間が書いたソースコードを機械が実行できるコードに変換するプログラムです。この変換を 3 つのフェーズに分けることで、各段階の責務が明確になり、実装が容易になります。

```
ソースコード      トークン列         AST            アセンブリ
"int main()..." ──> [Int, Ident, ...] ──> Program{...} ──> ".globl main\n..."
                 字句解析           構文解析          コード生成
                 (Lexer)          (Parser)         (Codegen)
```

1. **字句解析（Lexical Analysis）**: ソースコードの文字列をトークン（意味のある最小単位）の列に分解する
2. **構文解析（Syntactic Analysis）**: トークン列を文法規則に従って AST（抽象構文木）に変換する
3. **コード生成（Code Generation）**: AST を走査してターゲットアーキテクチャのアセンブリを出力する

### なぜ RV32I を出力先にするのか

第 1 章で RISC-V エミュレータを作りました。chibicc が出力するアセンブリを chibiriscv（またはQEMU）で実行すれば、「C のソースコードを書いて、自作コンパイラでコンパイルし、自作エミュレータで実行する」という一貫した体験ができます。RISC-V の命令セットはシンプルなので、コード生成の実装も比較的容易です。

### 再帰下降パーサ

再帰下降パーサは、文法規則の各非終端記号をひとつの関数として実装するパーサです。文法が再帰的な構造を持つとき、パーサの関数も再帰的に呼び出されます。実装が直感的で理解しやすいため、手書きパーサの定番手法です。

## ステップバイステップの実装ガイド

### プロジェクト構成

```
crates/chibicc/
├── Cargo.toml
└── src/
    ├── lib.rs       # モジュール宣言
    ├── main.rs      # エントリポイント
    ├── types.rs     # 型定義
    ├── lexer.rs     # 字句解析
    ├── parser.rs    # 構文解析
    └── codegen.rs   # コード生成
```

### Step 1: 型を定義する

まず、コンパイラが扱う C の型を定義します。

```rust
// crates/chibicc/src/types.rs

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Void,
}
```

現時点では `int` と `void` だけです。後から型を追加する際にはこの列挙型を拡張します。

### Step 2: 字句解析器を実装する

字句解析器は、ソースコードの文字列をトークンの列に変換します。空白を読み飛ばし、数値・識別子・記号をそれぞれ対応するトークンに変換します。

```rust
// crates/chibicc/src/lexer.rs

use chibicommon::{ChibiError, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Int,       // "int"
    Return,    // "return"
    Ident(String),
    Number(i64),
    LParen,    // '('
    RParen,    // ')'
    LBrace,    // '{'
    RBrace,    // '}'
    Semicolon, // ';'
    Eof,
}
```

トークナイザの本体は `Peekable<Chars>` イテレータを使って 1 文字先読みしながら処理します。

```rust
pub fn tokenize(input: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        match ch {
            '(' => { tokens.push(Token::LParen);    chars.next(); }
            ')' => { tokens.push(Token::RParen);    chars.next(); }
            '{' => { tokens.push(Token::LBrace);    chars.next(); }
            '}' => { tokens.push(Token::RBrace);    chars.next(); }
            ';' => { tokens.push(Token::Semicolon); chars.next(); }
            '0'..='9' => {
                let mut num = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() {
                        num.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let n = num
                    .parse::<i64>()
                    .map_err(|e| ChibiError::Parse(e.to_string()))?;
                tokens.push(Token::Number(n));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let mut ident = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        ident.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                match ident.as_str() {
                    "int" => tokens.push(Token::Int),
                    "return" => tokens.push(Token::Return),
                    _ => tokens.push(Token::Ident(ident)),
                }
            }
            _ => {
                return Err(ChibiError::Parse(
                    format!("unexpected character: '{ch}'")));
            }
        }
    }

    tokens.push(Token::Eof);
    Ok(tokens)
}
```

ポイント:
- 識別子を読み終えた後、キーワード（`int`, `return`）かどうかを判定する
- 末尾に `Token::Eof` を追加することで、パーサが入力の終わりを判定しやすくなる
- 未知の文字に遭遇した場合はエラーを返す

`int main() { return 42; }` をトークン化すると以下のようになります。

```
[Int, Ident("main"), LParen, RParen, LBrace, Return, Number(42), Semicolon, RBrace, Eof]
```

### Step 3: AST を定義する

構文解析の出力となる抽象構文木（AST）を定義します。

```rust
// crates/chibicc/src/parser.rs

#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(i64),
}

#[derive(Debug, PartialEq)]
pub enum Stmt {
    Return(Expr),
}

#[derive(Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub return_type: Type,
    pub body: Vec<Stmt>,
}

#[derive(Debug, PartialEq)]
pub struct Program {
    pub functions: Vec<Function>,
}
```

AST は「`int main() { return 42; }`」を以下のツリーで表現します。

```
Program
└── Function { name: "main", return_type: Int }
    └── body
        └── Stmt::Return
            └── Expr::Number(42)
```

### Step 4: 再帰下降パーサを実装する

パーサの内部状態はトークン列と現在位置だけです。

```rust
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}
```

パーサのユーティリティメソッド:

```rust
impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> &Token {
        let tok = &self.tokens[self.pos];
        self.pos += 1;
        tok
    }

    fn expect(&mut self, expected: &Token) -> Result<()> {
        let tok = self.advance().clone();
        if &tok != expected {
            return Err(ChibiError::Parse(
                format!("expected {expected:?}, got {tok:?}")));
        }
        Ok(())
    }
}
```

文法規則に対応する各パーサ関数:

```rust
impl Parser {
    // program = function*
    fn parse_program(&mut self) -> Result<Program> {
        let mut functions = Vec::new();
        while *self.peek() != Token::Eof {
            functions.push(self.parse_function()?);
        }
        Ok(Program { functions })
    }

    // function = type ident "(" ")" "{" stmt* "}"
    fn parse_function(&mut self) -> Result<Function> {
        self.expect(&Token::Int)?;
        let return_type = Type::Int;

        let name = match self.advance().clone() {
            Token::Ident(name) => name,
            tok => return Err(ChibiError::Parse(
                format!("expected identifier, got {tok:?}"))),
        };

        self.expect(&Token::LParen)?;
        self.expect(&Token::RParen)?;
        self.expect(&Token::LBrace)?;

        let mut body = Vec::new();
        while *self.peek() != Token::RBrace {
            body.push(self.parse_stmt()?);
        }
        self.expect(&Token::RBrace)?;

        Ok(Function { name, return_type, body })
    }

    // stmt = "return" expr ";"
    fn parse_stmt(&mut self) -> Result<Stmt> {
        self.expect(&Token::Return)?;
        let expr = self.parse_expr()?;
        self.expect(&Token::Semicolon)?;
        Ok(Stmt::Return(expr))
    }

    // expr = number
    fn parse_expr(&mut self) -> Result<Expr> {
        match self.advance().clone() {
            Token::Number(n) => Ok(Expr::Number(n)),
            tok => Err(ChibiError::Parse(
                format!("expected expression, got {tok:?}"))),
        }
    }
}
```

公開インタフェース:

```rust
pub fn parse(tokens: Vec<Token>) -> Result<Program> {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}
```

ポイント:
- 各関数が文法規則の 1 つに対応する。`parse_program` は `function*` を、`parse_function` は `type ident "(" ")" "{" stmt* "}"` をパースする
- `peek` で先読みし、`advance` でトークンを消費する
- `expect` は特定のトークンを期待し、異なるトークンが来た場合はエラーを返す

### Step 5: コード生成器を実装する

AST を深さ優先で走査し、対応する RISC-V アセンブリを文字列として組み立てます。

```rust
// crates/chibicc/src/codegen.rs

use crate::parser::{Expr, Function, Program, Stmt};

pub fn generate(program: &Program) -> String {
    let mut output = String::new();
    for func in &program.functions {
        output.push_str(&gen_function(func));
    }
    output
}

fn gen_function(func: &Function) -> String {
    let mut out = String::new();
    out.push_str(&format!("  .globl {}\n", func.name));
    out.push_str(&format!("{}:\n", func.name));
    for stmt in &func.body {
        out.push_str(&gen_stmt(stmt));
    }
    out
}

fn gen_stmt(stmt: &Stmt) -> String {
    match stmt {
        Stmt::Return(expr) => {
            let mut out = gen_expr(expr);
            out.push_str("  ret\n");
            out
        }
    }
}

fn gen_expr(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => format!("  li a0, {n}\n"),
    }
}
```

生成されるアセンブリの解説:

```asm
  .globl main       # main シンボルを外部から見えるようにする
main:                # main ラベル
  li a0, 42          # a0 レジスタに 42 をロード（RISC-V の戻り値規約）
  ret                # 呼び出し元にリターン
```

RISC-V の呼び出し規約では、関数の戻り値は `a0` レジスタに格納します。`li`（load immediate）は疑似命令で、アセンブラが `addi` 命令に展開します。

### Step 6: すべてを繋げる

```rust
// crates/chibicc/src/main.rs

use chibicc::codegen::generate;
use chibicc::lexer::tokenize;
use chibicc::parser::parse;

fn main() {
    let source = "int main() { return 42; }";

    println!("=== chibicc ===");
    println!("Source: {source}");
    println!();

    let tokens = tokenize(source).expect("tokenize failed");
    let program = parse(tokens).expect("parse failed");
    let asm = generate(&program);

    println!("Generated assembly:");
    println!("{asm}");
}
```

データの流れ:

```
"int main() { return 42; }"
    │ tokenize()
    v
[Int, Ident("main"), LParen, RParen, LBrace, Return, Number(42), Semicolon, RBrace, Eof]
    │ parse()
    v
Program { functions: [Function { name: "main", return_type: Int, body: [Return(Number(42))] }] }
    │ generate()
    v
"  .globl main\nmain:\n  li a0, 42\n  ret\n"
```

## 動作確認方法

### プログラムの実行

```bash
cargo run -p chibicc
```

期待される出力:

```
=== chibicc ===
Source: int main() { return 42; }

Generated assembly:
  .globl main
main:
  li a0, 42
  ret
```

### テストの実行

```bash
cargo test -p chibicc
```

プロジェクトには以下のテストが含まれています。

- **`tokenize_return_42`**: `int main() { return 42; }` が正しいトークン列に分解されることを検証
- **`parse_return_42`**: トークン列が正しい AST に変換されることを検証
- **`codegen_return_42`**: AST が期待通りのアセンブリ文字列に変換されることを検証

### 生成されたアセンブリの実行（発展）

生成されたアセンブリを RISC-V ツールチェインでアセンブル・リンクし、QEMU で実行できます。

```bash
# アセンブリをファイルに保存
cargo run -p chibicc > output.s

# RISC-V ツールチェインでアセンブル・リンク
riscv32-unknown-elf-as output.s -o output.o
riscv32-unknown-elf-ld output.o -o output

# QEMU で実行
qemu-riscv32 output
echo $?  # => 42
```

## 次のステップ

ここまでで `return <数値>;` だけをコンパイルできるようになりました。以下の課題に挑戦してコンパイラを拡張してみてください。

1. **四則演算**: `+`, `-`, `*`, `/` 演算子をサポートする。パーサに優先順位を導入し、コード生成ではスタックマシン方式でレジスタを管理する
2. **ローカル変数**: `int x = 10;` のような変数宣言をサポートする。スタックフレーム上に変数を配置する
3. **比較演算と if 文**: `==`, `!=`, `<`, `>` と `if`/`else` を実装する。コード生成で分岐命令（`beq`, `bne`）を使う
4. **while ループ**: `while` 文を実装し、ラベルとジャンプ命令でループを構成する
5. **関数呼び出し**: 引数を `a0`-`a7` レジスタに渡し、`call` 命令で関数を呼ぶ

---

前の章: [第 2 章: 小さな OS -- chibios](./02-os.md)
次の章: [第 4 章: JavaScript エンジン -- chibijs](./04-js-engine.md)
