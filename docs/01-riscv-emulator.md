# 第 1 章: RISC-V エミュレータ -- chibiriscv

## 概要

この章では、RISC-V の RV32I 基本整数命令セットをソフトウェアで実行する CPU エミュレータを Rust で実装します。

学ぶこと:

- RISC-V ISA（Instruction Set Architecture）の基本設計思想
- RV32I の 32 本の汎用レジスタとプログラムカウンタ
- 命令のビットフィールド構造（opcode, rd, rs1, funct3, imm）
- フェッチ・デコード・実行サイクルのプログラミング

完成すると `addi x1, x0, 42`（レジスタ x1 に 42 を代入）が実行できるエミュレータになります。

## 背景知識

### なぜ RISC-V なのか

RISC-V は、命令セットが公開されたオープンな ISA です。x86 のように歴史的な互換性のための複雑さがなく、仕様が小さいため教育に最適です。RV32I の基本命令セットは 40 種類程度しかなく、1 章分で核心部分を実装できます。

### フェッチ・デコード・実行サイクル

CPU は次の 3 ステップを繰り返し動作します。

```
┌─────────┐     ┌─────────┐     ┌─────────┐
│  Fetch   │ ──> │  Decode  │ ──> │ Execute  │
│  (取得)   │     │  (解読)   │     │  (実行)   │
└─────────┘     └─────────┘     └─────────┘
     ^                                 │
     └─────────────────────────────────┘
            PC を進めて次の命令へ
```

1. **Fetch**: プログラムカウンタ（PC）が指すメモリアドレスから 32 ビットの命令を読み出す
2. **Decode**: 読み出したビット列を opcode, rd, rs1, imm などのフィールドに分解する
3. **Execute**: デコード結果に基づいてレジスタやメモリを操作する

### RV32I の命令エンコーディング

RISC-V の命令は全て 32 ビット固定長です。I 形式（即値命令）のフォーマットは以下の通りです。

```
 31        20 19   15 14  12 11    7 6      0
┌────────────┬───────┬──────┬───────┬────────┐
│  imm[11:0] │  rs1  │funct3│  rd   │ opcode │
│  12 bits   │ 5 bits│3 bits│ 5 bits│ 7 bits │
└────────────┴───────┴──────┴───────┴────────┘
```

例えば `addi x1, x0, 42` は次のようにエンコードされます。

```
imm = 42 (0x02A) = 000000101010
rs1 = x0 = 00000
funct3 = 000 (ADDI)
rd = x1 = 00001
opcode = 0010011 (OP-IMM)

= 00000010101000000000000010010011
= 0x02A00093
```

## ステップバイステップの実装ガイド

### プロジェクト構成

```
crates/chibiriscv/
├── Cargo.toml
└── src/
    ├── lib.rs       # モジュール宣言
    ├── main.rs      # エントリポイント
    ├── cpu.rs       # CPU 構造体とステップ処理
    ├── decode.rs    # 命令デコーダ
    ├── execute.rs   # 命令実行
    └── memory.rs    # メモリ
```

### Step 1: メモリを実装する

最初に、CPU がアクセスするメモリを用意します。RISC-V はリトルエンディアンなので、32 ビット値の読み書きでバイト順に注意が必要です。

```rust
// crates/chibiriscv/src/memory.rs

const MEMORY_SIZE: usize = 128 * 1024 * 1024; // 128MB

pub struct Memory {
    data: Vec<u8>,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            data: vec![0; MEMORY_SIZE],
        }
    }

    pub fn load32(&self, addr: u32) -> u32 {
        let addr = addr as usize;
        u32::from_le_bytes([
            self.data[addr],
            self.data[addr + 1],
            self.data[addr + 2],
            self.data[addr + 3],
        ])
    }

    pub fn store32(&mut self, addr: u32, value: u32) {
        let addr = addr as usize;
        let bytes = value.to_le_bytes();
        self.data[addr] = bytes[0];
        self.data[addr + 1] = bytes[1];
        self.data[addr + 2] = bytes[2];
        self.data[addr + 3] = bytes[3];
    }

    pub fn load_program(&mut self, program: &[u8], offset: u32) {
        let offset = offset as usize;
        self.data[offset..offset + program.len()].copy_from_slice(program);
    }
}
```

ポイント:
- `u32::from_le_bytes` でリトルエンディアンのバイト列を 32 ビット整数に変換
- `load_program` はバイナリプログラムをメモリの指定アドレスにロード

### Step 2: 命令をデコードする

32 ビットの生の命令語から、各フィールドをビット演算で取り出します。

```rust
// crates/chibiriscv/src/decode.rs

/// デコード済み RISC-V 命令
#[derive(Debug, PartialEq)]
pub enum Instruction {
    /// ADDI rd, rs1, imm
    Addi { rd: u8, rs1: u8, imm: i32 },
    /// 未知の命令
    Unknown(u32),
}

/// 32 ビット命令をデコード
pub fn decode(inst: u32) -> Instruction {
    let opcode = inst & 0x7F;

    match opcode {
        // I-type: OP-IMM
        0b0010011 => {
            let rd = ((inst >> 7) & 0x1F) as u8;
            let funct3 = (inst >> 12) & 0x07;
            let rs1 = ((inst >> 15) & 0x1F) as u8;
            let imm = (inst as i32) >> 20; // 符号拡張

            match funct3 {
                0b000 => Instruction::Addi { rd, rs1, imm },
                _ => Instruction::Unknown(inst),
            }
        }
        _ => Instruction::Unknown(inst),
    }
}
```

ポイント:
- `inst & 0x7F` で下位 7 ビット（opcode）を抽出
- `(inst as i32) >> 20` は **算術右シフト** になり、即値の符号拡張が自動的に行われる
- `funct3` で同じ opcode 内の命令を区別する（ADDI は `000`）

### Step 3: 命令を実行する

デコード結果に従って CPU の状態を更新します。

```rust
// crates/chibiriscv/src/execute.rs

use crate::cpu::Cpu;
use crate::decode::Instruction;

pub fn execute(cpu: &mut Cpu, inst: &Instruction) {
    match inst {
        Instruction::Addi { rd, rs1, imm } => {
            let value = cpu.reg(*rs1).wrapping_add(*imm as u32);
            cpu.set_reg(*rd, value);
        }
        Instruction::Unknown(raw) => {
            eprintln!("Unknown instruction: {raw:#010X}");
        }
    }
}
```

ポイント:
- `wrapping_add` でオーバーフロー時にパニックせずラップアラウンドさせる
- RISC-V では `x0` レジスタは常に 0（`set_reg` 側でガードする）

### Step 4: CPU を組み立てる

メモリ・デコーダ・実行器を統合する CPU 構造体を作ります。

```rust
// crates/chibiriscv/src/cpu.rs

use crate::decode;
use crate::execute;
use crate::memory::Memory;

const NUM_REGS: usize = 32;

pub struct Cpu {
    regs: [u32; NUM_REGS],
    pub pc: u32,
    pub memory: Memory,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            regs: [0; NUM_REGS],
            pc: 0,
            memory: Memory::new(),
        }
    }

    pub fn reg(&self, index: u8) -> u32 {
        self.regs[index as usize]
    }

    pub fn set_reg(&mut self, index: u8, value: u32) {
        if index != 0 {
            // x0 is always zero
            self.regs[index as usize] = value;
        }
    }

    /// Fetch, decode, and execute one instruction
    pub fn step(&mut self) {
        let raw = self.memory.load32(self.pc);
        let inst = decode::decode(raw);
        execute::execute(self, &inst);
        self.pc += 4;
    }

    pub fn dump_regs(&self) {
        for i in 0..NUM_REGS {
            if self.regs[i] != 0 {
                println!("x{i:02} = {:#010X} ({})", self.regs[i], self.regs[i]);
            }
        }
    }
}
```

`step` メソッドが、まさにフェッチ・デコード・実行サイクルそのものです。

1. `self.memory.load32(self.pc)` -- **Fetch**: PC が指すアドレスから 32 ビット読む
2. `decode::decode(raw)` -- **Decode**: ビット列を `Instruction` 列挙型に変換
3. `execute::execute(self, &inst)` -- **Execute**: CPU 状態を更新
4. `self.pc += 4` -- 次の命令へ（32 ビット = 4 バイト）

### Step 5: エントリポイント

```rust
// crates/chibiriscv/src/main.rs

use chibiriscv::cpu::Cpu;

fn main() {
    let mut cpu = Cpu::new();

    // Program: addi x1, x0, 42
    let program: [u8; 4] = 0x02A00093_u32.to_le_bytes();
    cpu.memory.load_program(&program, 0);

    println!("=== chibiriscv ===");
    println!("Program: addi x1, x0, 42");
    cpu.step();
    println!("After execution:");
    cpu.dump_regs();
    println!("PC = {:#010X}", cpu.pc);
}
```

## 動作確認方法

### プログラムの実行

```bash
cargo run -p chibiriscv
```

期待される出力:

```
=== chibiriscv ===
Program: addi x1, x0, 42
After execution:
x01 = 0x0000002A (42)
PC = 0x00000004
```

x1 レジスタに 42 が格納され、PC が 4（次の命令アドレス）に進んでいることが確認できます。

### テストの実行

```bash
cargo test -p chibiriscv
```

プロジェクトには以下のテストが含まれています。

- **`x0_is_always_zero`**: レジスタ x0 への書き込みが無視されることを検証
- **`step_addi`**: `addi x1, x0, 42` のフェッチ・デコード・実行が正しく動作することを検証
- **`decode_addi`**: `0x02A00093` が正しく `Addi { rd: 1, rs1: 0, imm: 42 }` にデコードされることを検証
- **`load_store_roundtrip`**: メモリの読み書きが一致することを検証

## 次のステップ

ここまでで ADDI 命令だけを実装しました。以下の課題に挑戦して、エミュレータを拡張してみてください。

1. **R 形式命令の追加**: `add`, `sub`, `and`, `or`, `xor` など、レジスタ間演算を実装する
2. **分岐命令**: `beq`, `bne` を実装して、ループが動くようにする
3. **メモリアクセス命令**: `lw`（ロード）と `sw`（ストア）を実装する
4. **ECALL の実装**: 環境呼び出しを実装し、第 2 章の OS と連携させる準備をする
5. **バイナリローダ**: ELF ファイルを読み込んで実行できるようにする

これらを全て実装すると、第 3 章で作る C コンパイラの出力を直接実行できるようになります。

---

次の章: [第 2 章: 小さな OS -- chibios](./02-os.md)
