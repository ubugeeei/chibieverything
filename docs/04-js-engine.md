# 第 4 章: JavaScript エンジン -- chibijs

## 概要

この章では、JavaScript のサブセットを実行するツリーウォーキングインタプリタを Rust で実装します。変数宣言（`let`）と四則演算、文字列・真偽値リテラルをサポートします。

学ぶこと:

- JavaScript の値をどう表現するか（動的型付けの実装）
- 字句解析器による JS 構文のトークン化
- 演算子の優先順位を反映した AST 構造
- AST を再帰的に走査して評価するツリーウォーキングインタプリタ
- 変数環境（スコープ）の管理

完成すると `let x = 1 + 2;` を実行して `x` の値が `3` になることを確認できます。

## 背景知識

### コンパイラ vs インタプリタ

第 3 章ではコンパイラ（ソースコードをアセンブリに **変換** するもの）を作りました。この章ではインタプリタ（ソースコードを **直接実行** するもの）を作ります。

```
コンパイラ (chibicc):
  ソースコード ──> AST ──> アセンブリ（ファイル出力）

インタプリタ (chibijs):
  ソースコード ──> AST ──> 実行結果（その場で計算）
```

ツリーウォーキングインタプリタは、AST のノードを再帰的に訪問しながらその場で計算を行います。JIT コンパイルやバイトコード VM に比べると遅いですが、実装が最もシンプルで理解しやすい方式です。

### JavaScript の動的型付け

C では変数の型がコンパイル時に決まりますが、JavaScript では実行時に型が決まります。`let x = 42;` の `x` は数値ですが、後から `x = "hello"` と文字列を代入することも可能です。この動的型付けを Rust で実現するために、全ての JS の値を包む列挙型 `JsValue` を用意します。

### 演算子の優先順位

`1 + 2 * 3` は `1 + (2 * 3) = 7` であって `(1 + 2) * 3 = 9` ではありません。パーサで優先順位を正しく扱うために、優先順位の低い演算子から順に関数を定義し、優先順位の高い関数を再帰的に呼び出します。

```
parse_expr        （最も低い優先順位から開始）
  └── parse_additive     （+, -）
        └── parse_multiplicative  （*, /）
              └── parse_primary      （リテラル、識別子）
```

## ステップバイステップの実装ガイド

### プロジェクト構成

```
crates/chibijs/
├── Cargo.toml
└── src/
    ├── lib.rs          # モジュール宣言
    ├── main.rs         # エントリポイント
    ├── value.rs        # JS の値型
    ├── lexer.rs        # 字句解析
    ├── ast.rs          # AST 定義
    ├── parser.rs       # 構文解析
    ├── interpreter.rs  # インタプリタ
    └── runtime.rs      # 実行環境（変数スコープ）
```

### Step 1: JS の値を表現する

JavaScript の値を Rust の列挙型で表現します。

```rust
// crates/chibijs/src/value.rs

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum JsValue {
    Number(f64),
    String(String),
    Bool(bool),
    Undefined,
    Null,
}

impl fmt::Display for JsValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsValue::Number(n) => write!(f, "{n}"),
            JsValue::String(s) => write!(f, "{s}"),
            JsValue::Bool(b) => write!(f, "{b}"),
            JsValue::Undefined => write!(f, "undefined"),
            JsValue::Null => write!(f, "null"),
        }
    }
}
```

ポイント:
- JavaScript の数値は全て IEEE 754 倍精度浮動小数点数なので `f64` を使用
- `Display` トレイトを実装して、`console.log` 相当の出力に使う
- `Undefined` と `Null` は JavaScript 特有の「値がない」を表す 2 種類の型

### Step 2: 字句解析器を実装する

JavaScript の字句解析では、chibicc と比べて文字列リテラル、浮動小数点数、`$` を含む識別子など JS 固有の構文を扱います。

```rust
// crates/chibijs/src/lexer.rs

use chibicommon::{ChibiError, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    String(String),
    Ident(String),
    Let,
    True,
    False,
    Plus,
    Minus,
    Star,
    Slash,
    Eq,        // '='
    Semicolon, // ';'
    Eof,
}
```

トークナイザ本体で注目すべき点は、文字列リテラルの処理です。

```rust
'"' | '\'' => {
    let quote = ch;
    chars.next();
    let mut s = String::new();
    while let Some(&c) = chars.peek() {
        if c == quote {
            chars.next();
            break;
        }
        s.push(c);
        chars.next();
    }
    tokens.push(Token::String(s));
}
```

JavaScript ではシングルクォートとダブルクォートの両方で文字列を定義できるため、開始クォート文字を記録して同じ文字で閉じるまで読み進めます。

また、数値リテラルでは小数点を含む浮動小数点数を扱います。

```rust
'0'..='9' => {
    let mut num = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || c == '.' {
            num.push(c);
            chars.next();
        } else {
            break;
        }
    }
    let n = num
        .parse::<f64>()
        .map_err(|e| ChibiError::Parse(e.to_string()))?;
    tokens.push(Token::Number(n));
}
```

`let x = 1 + 2;` をトークン化すると以下のようになります。

```
[Let, Ident("x"), Eq, Number(1.0), Plus, Number(2.0), Semicolon, Eof]
```

### Step 3: AST を定義する

```rust
// crates/chibijs/src/ast.rs

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    String(String),
    Bool(bool),
    Ident(String),
    BinaryOp {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let { name: String, init: Expr },
    Expr(Expr),
}

pub type Program = Vec<Stmt>;
```

chibicc の AST との違い:
- **`Box<Expr>`**: 二項演算は再帰的な構造を持つため、`Box` でヒープに配置する。Rust では再帰的なデータ型はサイズが不定になるため `Box` が必要
- **`BinOp`**: 演算子を独立した列挙型にして拡張しやすくする
- **`Program = Vec<Stmt>`**: JS はトップレベルに文が並ぶため、関数定義のラッパーは不要

`let x = 1 + 2;` の AST:

```
Stmt::Let { name: "x" }
└── init: BinaryOp { op: Add }
    ├── left: Number(1.0)
    └── right: Number(2.0)
```

### Step 4: 演算子の優先順位を扱うパーサ

```rust
// crates/chibijs/src/parser.rs （抜粋）

impl Parser {
    fn parse_expr(&mut self) -> Result<Expr> {
        self.parse_additive()
    }

    // 加算・減算（低い優先順位）
    fn parse_additive(&mut self) -> Result<Expr> {
        let mut left = self.parse_multiplicative()?;
        loop {
            match self.peek() {
                Token::Plus => {
                    self.advance();
                    let right = self.parse_multiplicative()?;
                    left = Expr::BinaryOp {
                        op: BinOp::Add,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                Token::Minus => {
                    self.advance();
                    let right = self.parse_multiplicative()?;
                    left = Expr::BinaryOp {
                        op: BinOp::Sub,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }
        Ok(left)
    }

    // 乗算・除算（高い優先順位）
    fn parse_multiplicative(&mut self) -> Result<Expr> {
        let mut left = self.parse_primary()?;
        loop {
            match self.peek() {
                Token::Star => {
                    self.advance();
                    let right = self.parse_primary()?;
                    left = Expr::BinaryOp {
                        op: BinOp::Mul,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                Token::Slash => {
                    self.advance();
                    let right = self.parse_primary()?;
                    left = Expr::BinaryOp {
                        op: BinOp::Div,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }
        Ok(left)
    }

    // リテラル・識別子（最も高い優先順位）
    fn parse_primary(&mut self) -> Result<Expr> {
        match self.advance() {
            Token::Number(n) => Ok(Expr::Number(n)),
            Token::String(s) => Ok(Expr::String(s)),
            Token::True => Ok(Expr::Bool(true)),
            Token::False => Ok(Expr::Bool(false)),
            Token::Ident(name) => Ok(Expr::Ident(name)),
            tok => Err(ChibiError::Parse(
                format!("expected expression, got {tok:?}"))),
        }
    }
}
```

`1 + 2 * 3` をパースする流れ:

1. `parse_additive` が `parse_multiplicative` を呼ぶ
2. `parse_multiplicative` が `parse_primary` を呼び、`1` を得る
3. `parse_multiplicative` は `+` を見て `*` ではないのでループを抜けて `1` を返す
4. `parse_additive` は `+` を消費し、右辺として再び `parse_multiplicative` を呼ぶ
5. 右辺の `parse_multiplicative` は `2` を得た後 `*` を見て、`3` と乗算ノードを作る
6. 結果: `Add(1, Mul(2, 3))` -- 正しい優先順位

### Step 5: 実行環境を用意する

変数の値を管理する環境（スコープ）を `HashMap` で実装します。

```rust
// crates/chibijs/src/runtime.rs

use std::collections::HashMap;
use crate::value::JsValue;

pub struct Environment {
    variables: HashMap<String, JsValue>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&JsValue> {
        self.variables.get(name)
    }

    pub fn set(&mut self, name: String, value: JsValue) {
        self.variables.insert(name, value);
    }
}
```

現時点ではフラットな変数テーブルですが、ブロックスコープを実装する際にはスコープチェーン（親環境への参照）を追加します。

### Step 6: ツリーウォーキングインタプリタ

AST を再帰的に走査しながら各ノードを評価します。

```rust
// crates/chibijs/src/interpreter.rs

use chibicommon::{ChibiError, Result};
use crate::ast::{BinOp, Expr, Program, Stmt};
use crate::runtime::Environment;
use crate::value::JsValue;

pub fn interpret(program: &Program, env: &mut Environment) -> Result<JsValue> {
    let mut last = JsValue::Undefined;
    for stmt in program {
        last = exec_stmt(stmt, env)?;
    }
    Ok(last)
}

fn exec_stmt(stmt: &Stmt, env: &mut Environment) -> Result<JsValue> {
    match stmt {
        Stmt::Let { name, init } => {
            let value = eval_expr(init, env)?;
            env.set(name.clone(), value.clone());
            Ok(value)
        }
        Stmt::Expr(expr) => eval_expr(expr, env),
    }
}

fn eval_expr(expr: &Expr, env: &Environment) -> Result<JsValue> {
    match expr {
        Expr::Number(n) => Ok(JsValue::Number(*n)),
        Expr::String(s) => Ok(JsValue::String(s.clone())),
        Expr::Bool(b) => Ok(JsValue::Bool(*b)),
        Expr::Ident(name) => env
            .get(name)
            .cloned()
            .ok_or_else(|| ChibiError::Runtime(
                format!("{name} is not defined"))),
        Expr::BinaryOp { op, left, right } => {
            let l = eval_expr(left, env)?;
            let r = eval_expr(right, env)?;
            eval_binop(op, &l, &r)
        }
    }
}
```

二項演算の評価では、JS のセマンティクスに従って文字列の `+` 連結もサポートします。

```rust
fn eval_binop(op: &BinOp, left: &JsValue, right: &JsValue) -> Result<JsValue> {
    match (left, right) {
        (JsValue::Number(l), JsValue::Number(r)) => {
            let result = match op {
                BinOp::Add => l + r,
                BinOp::Sub => l - r,
                BinOp::Mul => l * r,
                BinOp::Div => l / r,
            };
            Ok(JsValue::Number(result))
        }
        (JsValue::String(l), JsValue::String(r)) if matches!(op, BinOp::Add) => {
            Ok(JsValue::String(format!("{l}{r}")))
        }
        _ => Err(ChibiError::Runtime(
            format!("cannot apply {op:?} to {left:?} and {right:?}"))),
    }
}
```

### Step 7: エントリポイント

```rust
// crates/chibijs/src/main.rs

use chibijs::interpreter::interpret;
use chibijs::lexer::tokenize;
use chibijs::parser::parse;
use chibijs::runtime::Environment;

fn main() {
    let source = "let x = 1 + 2;";

    println!("=== chibijs ===");
    println!("Source: {source}");
    println!();

    let tokens = tokenize(source).expect("tokenize failed");
    let program = parse(tokens).expect("parse failed");
    let mut env = Environment::new();
    let result = interpret(&program, &mut env).expect("runtime error");

    println!("Result: {result}");
    println!("x = {}", env.get("x").unwrap());
}
```

## 動作確認方法

### プログラムの実行

```bash
cargo run -p chibijs
```

期待される出力:

```
=== chibijs ===
Source: let x = 1 + 2;

Result: 3
x = 3
```

### テストの実行

```bash
cargo test -p chibijs
```

プロジェクトには以下のテストが含まれています。

- **`tokenize_let_expr`**: `let x = 1 + 2;` が正しいトークン列に分解されることを検証
- **`parse_let_add`**: トークン列が正しい AST（`Stmt::Let` + `BinaryOp::Add`）に変換されることを検証
- **`interpret_let_add`**: 実行後に `x` が `3.0` になることを検証

## 次のステップ

ここまでで変数宣言と四則演算が動くインタプリタができました。以下の課題に挑戦して拡張してみてください。

1. **比較演算子と if 文**: `==`, `!=`, `<`, `>` を実装し、`if`/`else` 文で条件分岐できるようにする
2. **while ループ**: `while` 文を実装してループ処理を可能にする
3. **関数定義と呼び出し**: `function add(a, b) { return a + b; }` のような関数をサポートする。クロージャにはスコープチェーンが必要になる
4. **console.log**: 組み込み関数として `console.log` を実装し、デバッグ出力を可能にする
5. **オブジェクトと配列**: `{ key: value }` と `[1, 2, 3]` をサポートする。`JsValue` にオブジェクト型と配列型を追加する
6. **第 5 章との統合**: chibrowser に chibijs を組み込んで、`<script>` タグ内の JavaScript を実行できるようにする

---

前の章: [第 3 章: C コンパイラ -- chibicc](./03-c-compiler.md)
次の章: [第 5 章: ブラウザエンジン -- chibrowser](./05-browser.md)
