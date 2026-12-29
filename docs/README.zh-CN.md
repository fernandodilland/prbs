# prbs

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![crates.io downloads](https://img.shields.io/crates/d/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![docs.rs](https://img.shields.io/docsrs/prbs?style=social&logo=docsdotrs)](https://docs.rs/prbs)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prbs/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prbs/actions/workflows/ci.yml)

用于测试线缆、无线电或串口的伪随机码型，以及一个统计接收错误比特数的检测器。

```rust
use prbs::{Checker, Generator, Pattern};

let mut bytes = [0; 10_000];
Generator::new(Pattern::PRBS31).fill(&mut bytes);

bytes[3000] ^= 0b0100_0001; // The line changes two bits.

let mut checker = Checker::new(Pattern::PRBS31);
checker.push(&bytes);

let count = checker.count();
assert_eq!(count.errors, 2);
assert!(count.upper_bound(0.95) < 8e-5);
```

一端发送一个看似随机但实际已知的码型，另一端进行比对。难点在于检测器。简单的检测器根据之前收到的比特预测下一个比特，因此每个错误会被计三次：400,000 比特中有 440 个错误比特时，它会报告 1,314 个。本库的检测器只用收到的比特来定位，之后便自行生成码型。

它不需要标准库，也不分配内存。

## 用法

```sh
cargo add prbs
```

- `Generator` 产生比特，或填充字节。`advance` 可以一次跳过任意数量的比特。
- `Checker` 用 `push` 接收字节，或用 `push_bit` 接收比特。它可以从码型的任意位置开始，字节也不必对齐。
- `count()` 给出已比对的比特数、错误数，以及丢失比特的次数（`slips`）和丢失码型的次数（`losses`）。
- `count().upper_bound(0.95)` 是该结果所允许的最高误码率。一百万比特没有错误并不意味着没有误码：它意味着每一百万比特中少于 3 个。
- `state()` 还会指出收到的比特是否反相，例如两根线接反的情况。

| | 多项式 | |
|---|---|---|
| `PRBS7` | x⁷ + x⁶ + 1 | |
| `PRBS9` | x⁹ + x⁵ + 1 | O.150, 5.1 |
| `PRBS11` | x¹¹ + x⁹ + 1 | O.150, 5.2 |
| `PRBS15` | x¹⁵ + x¹⁴ + 1 | O.150, 5.3，反相 |
| `PRBS20` | x²⁰ + x³ + 1 | O.150, 5.4 |
| `PRBS23` | x²³ + x¹⁸ + 1 | O.150, 5.6，反相 |
| `PRBS29` | x²⁹ + x²⁷ + 1 | O.150, 5.7，反相 |
| `PRBS31` | x³¹ + x²⁸ + 1 | O.150, 5.8，反相 |

`PRBS7` 不在 [ITU-T O.150](https://www.itu.int/rec/T-REC-O.150/en) 中，但几乎所有设备都支持它。

## 使用之前

- 第一个比特是每个字节的最高位。如果你的端口先发送最低位，请使用 `u8::reverse_bits`。
- 并非所有设备都对建议书中要求反相的码型做反相。为此可以使用 `Pattern::PRBS31.inverse()`，而检测器两种都接受。
- **启动时，它需要大约连续 100 个无错误的比特。** 使用 PRBS31 时，半数情况下，在无噪声的线路上需要 95 比特，误码率 5 % 时需要 1,900 比特，10 % 时需要 165,000 比特。在此之前收到的部分记在 `skipped` 中。
- **如果在本身有误码的线路上丢失了比特，它可能会计入一些虚假错误**，即从丢失比特处到连续正确收到约 100 个比特之间的错误。使用 PRBS31 时，当每 1,000 比特中有一个错误，每次丢失平均多计 3 个；当每 100 比特中有一个错误，则多计 44 个。在没有其他错误的线路上，不会多计。
- 如果最近 4,096 比特中有四分之一是错的，就判定码型丢失。这些比特不计入。
- 另一种长度为 2²⁰ − 1 比特、连续零不超过 14 个的码型（第 5.5 条），以及 PRBS13Q 等四电平码型，本库没有提供。
- 它不适用于密码学，也不能用来获取随机数。
- 它不收发任何数据：只生成和检查字节。检测速度为 70 到 190 MB/s，取决于码型。

## 它是如何测试的

- 生成的码型与按建议书描述编写的移位寄存器相同，并且前 3 百万比特与 [`comnum-mapping`](https://crates.io/crates/comnum-mapping) 的码型相同。所有码型的周期都经过检查。
- 当错误位于已知位置时，无论从哪个位置开始、比特是否反相，它计出的恰好就是这些错误。当有比特丢失或重复且没有其他错误时，它一个错误也不计。
- 它从不会锁定到噪声、其他码型，或恒为零或恒为一的线路上。
- 上限值与 SciPy 的结果相同，差异小于 2 × 10⁻⁹。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 只依赖 `libm`。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/prbs/discussions) 提问。

## 许可证

[prbs](https://github.com/fernandodilland/prbs) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
