# prbs

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![crates.io downloads](https://img.shields.io/crates/d/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![docs.rs](https://img.shields.io/docsrs/prbs?style=social&logo=docsdotrs)](https://docs.rs/prbs)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prbs/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prbs/actions/workflows/ci.yml)

ケーブル、無線、シリアルポートをテストするための擬似乱数パターンと、誤って届いたビットを数えるチェッカーです。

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

一方が、ランダムに見えても中身が既知のパターンを送り、もう一方が照合します。難しいのはチェッカーです。単純なものは、それまでに届いたビットから次のビットを予測するため、一つの誤りを三回数えます。400,000 ビット中の誤りが 440 個なのに、1,314 個と報告します。このチェッカーは、受信ビットを位置の特定にだけ使い、その後は自分でパターンを生成します。

標準ライブラリは不要で、メモリの確保もしません。

## 使い方

```sh
cargo add prbs
```

- `Generator` はビットを出力したり、バイト列を埋めたりします。`advance` は任意のビット数を一度に飛ばします。
- `Checker` は、`push` でバイトを、`push_bit` でビットを受け取ります。パターンのどの位置からでも開始でき、バイトの境界がそろっている必要もありません。
- `count()` は、比較したビット数、誤りの数、そしてビットの欠落（`slips`）やパターンの喪失（`losses`）が起きた回数を返します。
- `count().upper_bound(0.95)` は、結果から考えられる最大の誤り率です。百万ビットに誤りがなくても、誤りが存在しないという意味ではなく、百万ビットあたり 3 個未満という意味です。
- `state()` は、二本の線を入れ替えた場合のように、ビットが反転して届いているかも示します。

| | 多項式 | |
|---|---|---|
| `PRBS7` | x⁷ + x⁶ + 1 | |
| `PRBS9` | x⁹ + x⁵ + 1 | O.150、5.1 |
| `PRBS11` | x¹¹ + x⁹ + 1 | O.150、5.2 |
| `PRBS15` | x¹⁵ + x¹⁴ + 1 | O.150、5.3、反転 |
| `PRBS20` | x²⁰ + x³ + 1 | O.150、5.4 |
| `PRBS23` | x²³ + x¹⁸ + 1 | O.150、5.6、反転 |
| `PRBS29` | x²⁹ + x²⁷ + 1 | O.150、5.7、反転 |
| `PRBS31` | x³¹ + x²⁸ + 1 | O.150、5.8、反転 |

`PRBS7` は [ITU-T O.150](https://www.itu.int/rec/T-REC-O.150/en) には載っていませんが、ほぼすべての測定器が対応しています。

## 使う前に

- 各バイトの最上位ビットが最初のビットです。ポートが最下位ビットから送る場合は、`u8::reverse_bits` を使ってください。
- 勧告で反転するとされるパターンを、すべての機器が反転するわけではありません。そのために `Pattern::PRBS31.inverse()` があり、チェッカーはどちらも受け付けます。
- **開始には、誤りのないビットが約 100 個連続して必要です。** PRBS31 では、半数の場合、誤りのない回線で 95 ビット、誤り率 5 % で 1,900 ビット、10 % で 165,000 ビットかかりました。それより前の分は `skipped` に入ります。
- **誤りもある回線でビットが欠落すると、実際にはない誤りを数えることがあります**。欠落したビット以降、約 100 ビットが正しく届くまでの分です。PRBS31 では、一回の欠落につき、誤りが 1,000 ビットに一個なら平均 3 個、100 ビットに一個なら 44 個増えました。ほかに誤りのない回線では増えません。
- 直近の 4,096 ビットの四分の一が誤っていると、パターンを見失ったと判断します。その分は数えません。
- ゼロが 14 個を超えて連続しない、長さ 2²⁰ − 1 ビットのもう一つのパターン（5.5 節）と、PRBS13Q のような四値のパターンは含まれていません。
- 暗号用途や、乱数を得るためのものではありません。
- 送受信はしません。バイト列の生成と検査だけを行います。検査速度はパターンに応じて 70 から 190 MB/s です。

## テスト方法

- パターンは、勧告の記述どおりに書いたシフトレジスタや、[`comnum-mapping`](https://crates.io/crates/comnum-mapping) の出力と、最初の 3 百万ビットで一致します。周期はすべてのパターンで確かめています。
- 既知の位置に誤りを入れると、どの位置から始めても、ビットが反転していても、ちょうどその数を数えます。ビットの欠落や重複があり、ほかに誤りがない場合は、何も数えません。
- ノイズ、別のパターン、常にゼロか一のままの回線に同期することは決してありません。
- 限界値は SciPy の値と一致し、差は 2 × 10⁻⁹ 未満です。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートは `libm` だけです。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/prbs/discussions) をご利用ください。

## ライセンス

[prbs](https://github.com/fernandodilland/prbs) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
