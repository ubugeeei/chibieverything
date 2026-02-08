# 第 5 章: ブラウザエンジン -- chibrowser

## 概要

この章では、HTML をパースして DOM ツリーを構築するブラウザエンジンのコア部分を Rust で実装します。現時点では HTML パーサと DOM ツリーの構築・表示まで実装されており、CSS パーサ・レイアウトエンジン・レンダラは今後の拡張ポイントとして設計されています。

学ぶこと:

- ブラウザの内部アーキテクチャ（パイプライン全体像）
- DOM（Document Object Model）ツリーのデータ構造設計
- HTML パーサの実装（開始タグ・終了タグ・テキストノードの処理）
- 再帰下降による入れ子構造のパース
- CSS パーサ・レイアウトエンジン・レンダリングの設計指針

完成すると `<html><body><p>Hello</p></body></html>` が以下の DOM ツリーとして表示されます。

```
#document
  <html>
    <body>
      <p>
        "Hello"
```

## 背景知識

### ブラウザの内部パイプライン

ブラウザは HTML 文字列を受け取ってから画面にピクセルを描画するまで、複数のステージを経ます。

```
HTML 文字列    CSS 文字列
    │              │
    v              v
┌──────────┐  ┌──────────┐
│ HTML      │  │ CSS      │
│ Parser    │  │ Parser   │
└────┬─────┘  └────┬─────┘
     │              │
     v              v
  DOM ツリー    スタイルルール
     │              │
     └──────┬───────┘
            v
     ┌────────────┐
     │ Style      │  ← DOM ノードにスタイルを適用
     │ Resolution │
     └─────┬──────┘
           v
     ┌────────────┐
     │ Layout     │  ← 各ノードの位置・サイズを計算
     │ Engine     │
     └─────┬──────┘
           v
     ┌────────────┐
     │ Renderer   │  ← 画面にピクセルを描画
     └────────────┘
```

この章では最初の 2 ステージ（HTML パーサと DOM ツリー構築）を実装し、残りのステージは拡張課題として設計の方針を示します。

### DOM ツリー

DOM（Document Object Model）は、HTML 文書をツリー構造で表現するデータモデルです。ブラウザの内部では全ての操作がこの DOM ツリーに対して行われます。

```html
<html><body><p>Hello</p></body></html>
```

このHTMLは以下のDOMツリーになります。

```
Document
├── Element("html")
│   └── Element("body")
│       └── Element("p")
│           └── Text("Hello")
```

各ノードは「ノードの種類（要素、テキスト、ドキュメント）」と「子ノードのリスト」を持ちます。

## ステップバイステップの実装ガイド

### プロジェクト構成

```
crates/chibrowser/
├── Cargo.toml
└── src/
    ├── lib.rs         # モジュール宣言
    ├── main.rs        # エントリポイント
    ├── dom.rs         # DOM ノード定義
    ├── html/
    │   ├── mod.rs     # HTML モジュール
    │   └── parser.rs  # HTML パーサ
    ├── css/
    │   └── mod.rs     # CSS パーサ（未実装）
    ├── layout.rs      # レイアウトエンジン（未実装）
    └── render.rs      # レンダラ（未実装）
```

### Step 1: DOM ノードを定義する

DOM ノードは 3 種類あります。Document（ルート）、Element（HTML 要素）、Text（テキスト）です。

```rust
// crates/chibrowser/src/dom.rs

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    Document,
    Element(String),
    Text(String),
}

#[derive(Debug, Clone)]
pub struct Node {
    pub node_type: NodeType,
    pub children: Vec<Node>,
}
```

ノードの生成を簡潔にするファクトリメソッドを用意します。

```rust
impl Node {
    pub fn document() -> Self {
        Self {
            node_type: NodeType::Document,
            children: Vec::new(),
        }
    }

    pub fn element(tag: &str) -> Self {
        Self {
            node_type: NodeType::Element(tag.to_string()),
            children: Vec::new(),
        }
    }

    pub fn text(content: &str) -> Self {
        Self {
            node_type: NodeType::Text(content.to_string()),
            children: Vec::new(),
        }
    }

    pub fn add_child(&mut self, child: Node) {
        self.children.push(child);
    }
}
```

DOM ツリーの可視化のために `Display` トレイトを実装します。インデントで階層構造を表現します。

```rust
impl Node {
    fn fmt_indent(&self, f: &mut fmt::Formatter<'_>, indent: usize) -> fmt::Result {
        let pad = "  ".repeat(indent);
        match &self.node_type {
            NodeType::Document => {
                writeln!(f, "{pad}#document")?;
            }
            NodeType::Element(tag) => {
                writeln!(f, "{pad}<{tag}>")?;
            }
            NodeType::Text(text) => {
                writeln!(f, "{pad}\"{text}\"")?;
            }
        }
        for child in &self.children {
            child.fmt_indent(f, indent + 1)?;
        }
        Ok(())
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_indent(f, 0)
    }
}
```

### Step 2: HTML パーサを実装する

HTML パーサは文字列を 1 文字ずつ読み進めながら、タグとテキストを認識します。

```rust
// crates/chibrowser/src/html/parser.rs

use chibicommon::{ChibiError, Result};
use crate::dom::Node;

pub fn parse(input: &str) -> Result<Node> {
    let mut parser = HtmlParser::new(input);
    parser.parse_document()
}

struct HtmlParser {
    input: Vec<char>,
    pos: usize,
}
```

パーサの基本操作:

```rust
impl HtmlParser {
    fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn current(&self) -> char {
        self.input[self.pos]
    }

    fn advance(&mut self) -> char {
        let ch = self.input[self.pos];
        self.pos += 1;
        ch
    }

    fn skip_whitespace(&mut self) {
        while !self.eof() && self.current().is_whitespace() {
            self.advance();
        }
    }

    fn expect(&mut self, ch: char) -> Result<()> {
        if self.eof() || self.current() != ch {
            let got = if self.eof() {
                "EOF".to_string()
            } else {
                self.current().to_string()
            };
            return Err(ChibiError::Parse(
                format!("expected '{ch}', got '{got}'")));
        }
        self.advance();
        Ok(())
    }
}
```

ドキュメントのパース:

```rust
impl HtmlParser {
    fn parse_document(&mut self) -> Result<Node> {
        let mut doc = Node::document();
        self.skip_whitespace();
        while !self.eof() {
            let node = self.parse_node()?;
            doc.add_child(node);
            self.skip_whitespace();
        }
        Ok(doc)
    }

    fn parse_node(&mut self) -> Result<Node> {
        if self.current() == '<' {
            self.parse_element()
        } else {
            self.parse_text()
        }
    }
}
```

`parse_node` は現在の文字を見て、`<` なら要素、それ以外ならテキストとして処理を分岐します。

テキストノードのパース:

```rust
fn parse_text(&mut self) -> Result<Node> {
    let mut text = String::new();
    while !self.eof() && self.current() != '<' {
        text.push(self.advance());
    }
    Ok(Node::text(text.trim()))
}
```

`<` が現れるまで文字を読み続け、前後の空白を除去してテキストノードを作ります。

要素ノードのパース:

```rust
fn parse_element(&mut self) -> Result<Node> {
    // 開始タグ: <tagname>
    self.expect('<')?;
    let tag = self.parse_tag_name()?;
    self.expect('>')?;

    let mut element = Node::element(&tag);

    // 子ノード
    loop {
        self.skip_whitespace();
        if self.eof() {
            break;
        }
        // 終了タグのチェック: </
        if self.pos + 1 < self.input.len()
            && self.current() == '<'
            && self.input[self.pos + 1] == '/'
        {
            break;
        }
        let child = self.parse_node()?;
        element.add_child(child);
    }

    // 終了タグ: </tagname>
    self.expect('<')?;
    self.expect('/')?;
    let closing_tag = self.parse_tag_name()?;
    self.expect('>')?;

    if tag != closing_tag {
        return Err(ChibiError::Parse(
            format!("mismatched tags: <{tag}> and </{closing_tag}>")));
    }

    Ok(element)
}
```

パースの流れ（`<p>Hello</p>` の場合）:

1. `<` を消費
2. `parse_tag_name` で `"p"` を読み取り
3. `>` を消費
4. ループ開始: 現在位置は `H`、`<` ではないので `parse_text` へ
5. `"Hello"` を読み取ってテキストノードを作成
6. 現在位置は `<`、次が `/` なのでループ脱出
7. `</p>` を消費し、開始タグ名と一致することを確認

タグ名のパース:

```rust
fn parse_tag_name(&mut self) -> Result<String> {
    let mut name = String::new();
    while !self.eof() && self.current().is_alphanumeric() {
        name.push(self.advance());
    }
    if name.is_empty() {
        return Err(ChibiError::Parse("expected tag name".into()));
    }
    Ok(name)
}
```

### Step 3: エントリポイント

```rust
// crates/chibrowser/src/main.rs

use chibrowser::html::parser::parse;

fn main() {
    let html = "<html><body><p>Hello</p></body></html>";

    println!("=== chibrowser ===");
    println!("Input: {html}");
    println!();

    let dom = parse(html).expect("parse failed");
    println!("DOM Tree:");
    print!("{dom}");
}
```

### Step 4: CSS パーサの設計（未実装・今後の拡張）

CSS パーサは以下のようなデータ構造を出力する設計です。

```rust
// 設計案: crates/chibrowser/src/css/mod.rs

/// CSS セレクタ
pub enum Selector {
    Tag(String),        // p { ... }
    Class(String),      // .class { ... }
    Id(String),         // #id { ... }
}

/// CSS プロパティの値
pub enum Value {
    Keyword(String),    // "block", "red" など
    Length(f64, Unit),  // 16px, 1.5em
    Color(Color),       // #ff0000
}

pub enum Unit { Px, Em, Percent }

pub struct Color { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }

/// CSS ルール: セレクタ + 宣言のリスト
pub struct Rule {
    pub selectors: Vec<Selector>,
    pub declarations: Vec<Declaration>,
}

pub struct Declaration {
    pub name: String,
    pub value: Value,
}

pub struct Stylesheet {
    pub rules: Vec<Rule>,
}
```

### Step 5: レイアウトエンジンの設計（未実装・今後の拡張）

レイアウトエンジンは、DOM ツリーの各ノードに位置とサイズを割り当てます。

```rust
// 設計案: crates/chibrowser/src/layout.rs

/// 矩形領域
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// レイアウトボックス（CSS ボックスモデル）
pub struct LayoutBox {
    pub rect: Rect,
    pub box_type: BoxType,
    pub children: Vec<LayoutBox>,
}

pub enum BoxType {
    Block,    // ブロックレベル要素（div, p, ...）
    Inline,   // インラインレベル要素（span, a, ...）
    Anonymous, // テキストを包む匿名ボックス
}
```

レイアウトの計算は大きく 2 つのパスで行います。

1. **幅の計算（トップダウン）**: 親の幅から子の幅を決定
2. **高さの計算（ボトムアップ）**: 子の高さの合計から親の高さを決定

### Step 6: レンダラの設計（未実装・今後の拡張）

レンダラはレイアウトボックスを受け取り、ピクセルバッファに描画します。

```rust
// 設計案: crates/chibrowser/src/render.rs

pub struct Canvas {
    pub pixels: Vec<u8>,  // RGBA
    pub width: usize,
    pub height: usize,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            pixels: vec![255; width * height * 4], // 白で初期化
            width,
            height,
        }
    }

    pub fn fill_rect(&mut self, rect: &Rect, color: &Color) {
        // rect の範囲のピクセルを color で塗りつぶす
    }
}
```

## 動作確認方法

### プログラムの実行

```bash
cargo run -p chibrowser
```

期待される出力:

```
=== chibrowser ===
Input: <html><body><p>Hello</p></body></html>

DOM Tree:
#document
  <html>
    <body>
      <p>
        "Hello"
```

### テストの実行

```bash
cargo test -p chibrowser
```

プロジェクトには以下のテストが含まれています。

- **`parse_simple_html`**: `<html><body><p>Hello</p></body></html>` が正しい DOM ツリーに変換されることを検証。ドキュメントルートの子要素が `html`、その子が `body`、その子が `p`、その子が `"Hello"` テキストであることを確認

## 次のステップ

ここまでで HTML パーサと DOM ツリー構築ができました。以下の課題に挑戦してブラウザエンジンを拡張してみてください。

1. **属性のパース**: `<div id="app" class="container">` のような属性をパースする。`Node` に `HashMap<String, String>` の属性マップを追加する
2. **自己閉じタグ**: `<br>`, `<img>`, `<input>` などの void 要素をサポートする
3. **CSS パーサの実装**: `p { color: red; font-size: 16px; }` のようなスタイルシートをパースする
4. **スタイルの解決**: DOM ノードにマッチする CSS ルールを見つけ、computed style を計算する
5. **レイアウトエンジンの実装**: ブロックレイアウトを実装し、各ノードの位置とサイズを決定する
6. **レンダラの実装**: レイアウトボックスをピクセルバッファに描画し、PNG として出力する
7. **chibijs の統合**: `<script>` タグ内の JavaScript を第 4 章の chibijs で実行する。`Cargo.toml` には既に chibijs への依存が宣言されている

---

前の章: [第 4 章: JavaScript エンジン -- chibijs](./04-js-engine.md)
次の章: [第 6 章: Vue 風フレームワーク -- chibivue](./06-vue.md)
