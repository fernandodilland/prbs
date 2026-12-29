# prbs

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![crates.io downloads](https://img.shields.io/crates/d/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![docs.rs](https://img.shields.io/docsrs/prbs?style=social&logo=docsdotrs)](https://docs.rs/prbs)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prbs/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prbs/actions/workflows/ci.yml)

Los patrones pseudoaleatorios para probar un cable, un radio o un puerto serie, y un revisor que
cuenta los bits que llegan mal.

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

Un lado manda un patrón que parece azar pero es conocido, y el otro compara. Lo difícil es el
revisor. El sencillo predice cada bit con los que llegaron antes, así que cuenta cada error tres
veces: con 440 bits malos en 400,000, dice 1,314. Este solo los mira para encontrar el lugar, y
desde ahí genera el patrón por su cuenta.

No necesita la biblioteca estándar ni pide memoria.

## Uso

```sh
cargo add prbs
```

- `Generator` da bits o llena bytes. `advance` salta cualquier cantidad de bits de una vez.
- `Checker` recibe bytes con `push`, o bits con `push_bit`. Puede empezar en cualquier punto del
  patrón, y los bytes no tienen que estar alineados.
- `count()` da los bits comparados, los errores, y cuántas veces se perdieron algunos bits
  (`slips`) o el patrón (`losses`).
- `count().upper_bound(0.95)` es la tasa de error más alta que permite el resultado. Un millón de
  bits sin errores no quiere decir que no haya: quiere decir menos de 3 en cada millón.
- `state()` también dice si los bits llegan invertidos, como cuando hay dos cables cruzados.

| | Polinomio | |
|---|---|---|
| `PRBS7` | x⁷ + x⁶ + 1 | |
| `PRBS9` | x⁹ + x⁵ + 1 | O.150, 5.1 |
| `PRBS11` | x¹¹ + x⁹ + 1 | O.150, 5.2 |
| `PRBS15` | x¹⁵ + x¹⁴ + 1 | O.150, 5.3, invertido |
| `PRBS20` | x²⁰ + x³ + 1 | O.150, 5.4 |
| `PRBS23` | x²³ + x¹⁸ + 1 | O.150, 5.6, invertido |
| `PRBS29` | x²⁹ + x²⁷ + 1 | O.150, 5.7, invertido |
| `PRBS31` | x³¹ + x²⁸ + 1 | O.150, 5.8, invertido |

`PRBS7` no está en la [ITU-T O.150](https://www.itu.int/rec/T-REC-O.150/en), pero casi cualquier
equipo lo tiene.

## Antes de usarla

- El primer bit es el más alto de cada byte. Si tu puerto manda primero el más bajo, usa
  `u8::reverse_bits`.
- No todos los equipos invierten los patrones que la recomendación invierte. Para eso está
  `Pattern::PRBS31.inverse()`, y el revisor acepta los dos.
- **Para empezar necesita unos 100 bits seguidos sin errores.** Con PRBS31, la mitad de las veces
  tardó 95 bits en una línea limpia, 1,900 con 5 % de errores y 165,000 con 10 %. Lo que llega
  antes está en `skipped`.
- **Si se pierden bits en una línea que además tiene errores, puede contar algunos falsos**: los
  que van desde la pérdida hasta que llegan unos 100 bien. Con PRBS31, cada pérdida agregó 3 en
  promedio con un bit mal de cada 1,000, y 44 con uno de cada 100. En una línea sin otros errores,
  ninguno.
- El patrón se pierde si una cuarta parte de los últimos 4,096 bits está mal. Esos no se cuentan.
- No están el otro patrón de 2²⁰ − 1 bits, que nunca tiene más de 14 ceros seguidos (cláusula
  5.5), ni los de cuatro niveles, como PRBS13Q.
- No sirve para criptografía ni para obtener números al azar.
- No manda ni recibe nada: solo hace y revisa los bytes. Revisa entre 70 y 190 MB/s, según el
  patrón.

## Cómo se prueba

- Los patrones son iguales a los de un registro escrito como dice la recomendación, y a los de
  [`comnum-mapping`](https://crates.io/crates/comnum-mapping) en los primeros 3 millones de bits.
  El período se comprueba en cada uno.
- Con errores en lugares conocidos cuenta exactamente esos, desde cualquier punto y con los bits
  invertidos. Con bits perdidos o repetidos, y sin otros errores, no cuenta ninguno.
- Nunca se engancha con ruido, con otro patrón, ni con una línea que siempre es cero o uno.
- Los límites son iguales a los de SciPy, con una diferencia menor a 2 × 10⁻⁹.

## Versión mínima de Rust

Rust 1.88. Solo depende de `libm`.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/prbs/discussions) para las preguntas.

## Licencia

[prbs](https://github.com/fernandodilland/prbs) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
