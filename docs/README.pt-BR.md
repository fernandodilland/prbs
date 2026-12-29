# prbs

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![crates.io downloads](https://img.shields.io/crates/d/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![docs.rs](https://img.shields.io/docsrs/prbs?style=social&logo=docsdotrs)](https://docs.rs/prbs)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prbs/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prbs/actions/workflows/ci.yml)

Os padrões pseudoaleatórios para testar um cabo, um rádio ou uma porta serial, e um
verificador que conta os bits que chegam errados.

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

Um lado envia um padrão que parece aleatório mas é conhecido, e o outro compara. O verificador
é a parte difícil. O mais simples prevê cada bit a partir dos que chegaram antes, então conta
cada erro três vezes: com 440 bits errados em 400.000, ele diz 1.314. Este só os olha para
encontrar o ponto, e depois gera o padrão por conta própria.

Não precisa da biblioteca padrão e não aloca memória.

## Uso

```sh
cargo add prbs
```

- `Generator` dá bits, ou preenche bytes. `advance` salta qualquer número de bits de uma vez.
- `Checker` recebe bytes com `push`, ou bits com `push_bit`. Pode começar em qualquer ponto do
  padrão, e os bytes não precisam estar alinhados.
- `count()` dá os bits comparados, os erros e quantas vezes se perderam alguns bits (`slips`)
  ou o padrão (`losses`).
- `count().upper_bound(0.95)` é a maior taxa de erro que o resultado permite. Um milhão de
  bits sem erros não significa que não há nenhum: significa menos de 3 em cada milhão.
- `state()` também diz se os bits chegam invertidos, como quando dois fios são trocados.

| | Polinômio | |
|---|---|---|
| `PRBS7` | x⁷ + x⁶ + 1 | |
| `PRBS9` | x⁹ + x⁵ + 1 | O.150, 5.1 |
| `PRBS11` | x¹¹ + x⁹ + 1 | O.150, 5.2 |
| `PRBS15` | x¹⁵ + x¹⁴ + 1 | O.150, 5.3, invertido |
| `PRBS20` | x²⁰ + x³ + 1 | O.150, 5.4 |
| `PRBS23` | x²³ + x¹⁸ + 1 | O.150, 5.6, invertido |
| `PRBS29` | x²⁹ + x²⁷ + 1 | O.150, 5.7, invertido |
| `PRBS31` | x³¹ + x²⁸ + 1 | O.150, 5.8, invertido |

O `PRBS7` não está na [ITU-T O.150](https://www.itu.int/rec/T-REC-O.150/en), mas quase todos
os equipamentos o têm.

## Antes de usar

- O primeiro bit é o mais alto de cada byte. Se a sua porta envia o mais baixo primeiro, use
  `u8::reverse_bits`.
- Nem todos os equipamentos invertem os padrões que a recomendação inverte. Para isso existe
  `Pattern::PRBS31.inverse()`, e o verificador aceita os dois.
- **Para começar, ele precisa de cerca de 100 bits seguidos sem erros.** Com PRBS31, em metade
  das vezes foram precisos 95 bits em uma linha limpa, 1.900 com 5% de erros e 165.000 com
  10%. O que vem antes está em `skipped`.
- **Se bits se perdem em uma linha que também tem erros, ele pode contar alguns falsos**, os
  que vão dos bits perdidos até que uns 100 cheguem certos. Com PRBS31, cada perda acrescentou
  3 em média com um bit errado em 1.000, e 44 com um em 100. Em uma linha sem outros erros,
  nenhum.
- O padrão é dado como perdido se um quarto dos últimos 4.096 bits estiver errado. Esses não
  são contados.
- O outro padrão com 2²⁰ − 1 bits, que nunca tem mais de 14 zeros juntos (cláusula 5.5), e os
  de quatro níveis, como o PRBS13Q, não estão aqui.
- Não serve para criptografia, nem para obter números aleatórios.
- Ele não envia nem recebe nada: só gera e verifica os bytes. Verifica entre 70 e 190 MB/s,
  dependendo do padrão.

## Como é testado

- Os padrões são os mesmos que os de um registrador de deslocamento escrito como diz a
  recomendação, e que os do [`comnum-mapping`](https://crates.io/crates/comnum-mapping) nos
  primeiros 3 milhões de bits. O período é verificado em todos eles.
- Com erros em posições conhecidas, ele conta exatamente esses, a partir de qualquer ponto e
  com os bits invertidos. Com bits perdidos ou repetidos, e sem outros erros, não conta
  nenhum.
- Ele nunca sincroniza com ruído, com outro padrão ou com uma linha que está sempre em zero ou
  um.
- Os limites são os mesmos que os do SciPy, com uma diferença abaixo de 2 × 10⁻⁹.

## Versão mínima de Rust suportada

Rust 1.88. O crate depende apenas de `libm`.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/prbs/discussions) para
perguntas.

## Licença

O [prbs](https://github.com/fernandodilland/prbs) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
