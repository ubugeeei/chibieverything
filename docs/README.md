# chibieverything ハンズオン

> コンピュータの「すべて」をゼロから手作りするハンズオンチュートリアル

## このハンズオンについて

chibieverything は、コンピュータサイエンスの基盤となる要素技術を、ひとつひとつ自分の手で実装していくハンズオン教材です。CPU エミュレータから始まり、OS、C コンパイラ、JavaScript エンジン、ブラウザ、フロントエンドフレームワークまで、ソフトウェアスタックの全レイヤーを縦断します。

各章は独立して読めますが、前の章で作ったものが次の章の土台になるように設計されています。chibiriscv（RISC-V エミュレータ）の上で chibios（OS）が動き、chibicc（C コンパイラ）は RV32I のアセンブリを出力し、chibijs（JS エンジン）は chibrowser（ブラウザ）に組み込まれ、chibivue（Vue 風フレームワーク）はその上で動くアプリケーションを記述します。

## プロジェクト構成

```
chibieverything/
├── crates/
│   ├── chibicommon/     # 共通エラー型
│   ├── chibiriscv/      # RISC-V エミュレータ (Rust)
│   ├── chibios/         # 小さな OS (Rust, no_std)
│   ├── chibicc/         # C コンパイラ (Rust)
│   ├── chibijs/         # JavaScript エンジン (Rust)
│   └── chibrowser/      # ブラウザエンジン (Rust)
├── packages/
│   └── chibivue/        # Vue 風フレームワーク (TypeScript)
├── examples/
│   └── chibivue-app/    # chibivue サンプルアプリ
└── docs/                # このドキュメント群
```

## 目次

| 章 | タイトル | 何を作るか | 言語 |
|---|---|---|---|
| [01](./01-riscv-emulator.md) | RISC-V エミュレータ | RV32I の命令をフェッチ・デコード・実行する CPU エミュレータ | Rust |
| [02](./02-os.md) | 小さな OS | ベアメタル環境で UART 出力する `no_std` カーネル | Rust |
| [03](./03-c-compiler.md) | C コンパイラ | C のサブセットから RV32I アセンブリを生成するコンパイラ | Rust |
| [04](./04-js-engine.md) | JavaScript エンジン | 変数宣言・四則演算を実行するツリーウォーキングインタプリタ | Rust |
| [05](./05-browser.md) | ブラウザエンジン | HTML をパースして DOM ツリーを構築するレンダリングエンジン | Rust |
| [06](./06-vue.md) | Vue 風フレームワーク | リアクティビティ・仮想 DOM・コンポーネントを備えた UI フレームワーク | TypeScript |

## 前提知識

- Rust の基本文法（所有権、パターンマッチ、トレイト）
- TypeScript の基本文法（第 6 章のみ）
- ターミナル操作の基礎

## 環境構築

```bash
# Rust ツールチェインのインストール
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# RISC-V ターゲットの追加（第 2 章で使用）
rustup target add riscv32i-unknown-none-elf

# QEMU のインストール（第 2 章で使用）
# macOS:
brew install qemu
# Ubuntu:
# sudo apt install qemu-system-misc

# Node.js / pnpm のインストール（第 6 章で使用）
# https://nodejs.org/
# corepack enable && corepack prepare pnpm@latest --activate

# プロジェクトのクローンとビルド確認
git clone <repository-url> chibieverything
cd chibieverything
cargo test
```

## 各章の読み方

各章は以下の構成で統一されています。

1. **概要** -- この章で何を学ぶか
2. **背景知識** -- なぜこう設計するのか
3. **ステップバイステップの実装ガイド** -- コードスニペット付き
4. **動作確認方法** -- テストの実行やプログラムの起動
5. **次のステップ** -- 発展的な課題

コードを読むだけでなく、実際に手を動かしてみてください。各章末の「次のステップ」には、自分で拡張できる課題が載っています。

## ライセンス・謝辞

このプロジェクトは教育目的で作られています。名前の「chibi」は Rui Ueyama 氏の [chibicc](https://github.com/rui314/chibicc) に敬意を表しています。
