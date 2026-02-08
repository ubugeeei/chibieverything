# chibieverything

完全なコンピューティングスタックをスクラッチで最小実装するモノレポ。

```
RISC-V エミュレータ → OS → C コンパイラ → ブラウザ + JS エンジン → Vue.js
```

## Components

| Component | Description | Language |
|---|---|---|
| **chibiriscv** | RISC-V RV32I エミュレータ | Rust |
| **chibios** | 最小 OS (no_std, riscv32i target) | Rust |
| **chibicc** | 最小 C コンパイラ | Rust |
| **chibijs** | 最小 JS エンジン | Rust |
| **chibrowser** | 最小ブラウザ | Rust |
| **chibivue** | 最小 Vue.js | TypeScript |

## Getting Started

### Prerequisites

- [mise](https://mise.jdx.dev/) (recommended)
- Rust (stable)
- Node.js 24+
- pnpm

### Setup

```bash
mise install
mise run setup
```

### Build

```bash
# Rust workspace (excluding chibios)
cargo build --workspace --exclude chibios

# chibios (requires riscv32i target)
cargo build -p chibios --target riscv32i-unknown-none-elf

# chibivue
pnpm --filter chibivue run build
```

### Run

```bash
cargo run -p chibiriscv
cargo run -p chibicc
cargo run -p chibijs
cargo run -p chibrowser
```

### Test

```bash
cargo test --workspace --exclude chibios
```

### Lint

```bash
cargo fmt --all --check
cargo clippy --workspace --exclude chibios -- -D warnings
pnpm lint
```

## Documentation

ハンズオンチュートリアルは [docs/](./docs/) を参照してください。

## License

[MIT](./LICENSE)
