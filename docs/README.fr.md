# prbs

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![crates.io downloads](https://img.shields.io/crates/d/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![docs.rs](https://img.shields.io/docsrs/prbs?style=social&logo=docsdotrs)](https://docs.rs/prbs)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prbs/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prbs/actions/workflows/ci.yml)

Les séquences pseudo-aléatoires pour tester un câble, une radio ou un port série, et un
vérificateur qui compte les bits arrivés faux.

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

Un côté envoie une séquence qui paraît aléatoire mais qui est connue, et l'autre compare. Le
vérificateur est la partie difficile. La version simple prédit chaque bit à partir de ceux qui
sont arrivés avant, elle compte donc chaque erreur trois fois : avec 440 bits faux sur 400 000,
elle en annonce 1 314. Celui-ci ne les regarde que pour trouver la position, puis produit la
séquence par lui-même.

Il n'a pas besoin de la bibliothèque standard, et n'alloue pas de mémoire.

## Utilisation

```sh
cargo add prbs
```

- `Generator` donne des bits, ou remplit des octets. `advance` saute d'un coup n'importe quel
  nombre de bits.
- `Checker` reçoit des octets avec `push`, ou des bits avec `push_bit`. Il peut démarrer à
  n'importe quel point de la séquence, et les octets n'ont pas besoin d'être alignés.
- `count()` donne les bits comparés, les erreurs, et combien de fois des bits ont été perdus
  (`slips`) ou la séquence l'a été (`losses`).
- `count().upper_bound(0.95)` est le taux d'erreur le plus élevé que permet le résultat. Un
  million de bits sans erreur ne signifie pas qu'il n'y en a aucune : cela signifie qu'il y en
  a moins de 3 par million.
- `state()` indique aussi si les bits arrivent inversés, comme lorsque deux fils sont
  intervertis.

| | Polynôme | |
|---|---|---|
| `PRBS7` | x⁷ + x⁶ + 1 | |
| `PRBS9` | x⁹ + x⁵ + 1 | O.150, 5.1 |
| `PRBS11` | x¹¹ + x⁹ + 1 | O.150, 5.2 |
| `PRBS15` | x¹⁵ + x¹⁴ + 1 | O.150, 5.3, inversée |
| `PRBS20` | x²⁰ + x³ + 1 | O.150, 5.4 |
| `PRBS23` | x²³ + x¹⁸ + 1 | O.150, 5.6, inversée |
| `PRBS29` | x²⁹ + x²⁷ + 1 | O.150, 5.7, inversée |
| `PRBS31` | x³¹ + x²⁸ + 1 | O.150, 5.8, inversée |

`PRBS7` ne figure pas dans [ITU-T O.150](https://www.itu.int/rec/T-REC-O.150/en), mais presque
tous les appareils la proposent.

## Avant de l'utiliser

- Le premier bit est celui de poids fort de chaque octet. Si votre port envoie d'abord celui de
  poids faible, utilisez `u8::reverse_bits`.
- Les appareils n'inversent pas tous les séquences que la recommandation inverse. Pour cela, il
  y a `Pattern::PRBS31.inverse()`, et le vérificateur accepte les deux.
- **Pour démarrer, il a besoin d'environ 100 bits d'affilée sans erreur.** Avec PRBS31, une
  fois sur deux, il lui a fallu 95 bits sur une ligne propre, 1 900 avec 5 % d'erreurs et
  165 000 avec 10 %. Ce qui précède est compté dans `skipped`.
- **Si des bits sont perdus sur une ligne qui a aussi des erreurs, il peut en compter de
  fausses**, depuis les bits perdus jusqu'à ce qu'environ 100 arrivent corrects. Avec PRBS31,
  chaque perte en a ajouté 3 en moyenne avec un bit faux sur 1 000, et 44 avec un sur 100. Sur
  une ligne sans autres erreurs, aucune.
- La séquence est perdue si un quart des 4 096 derniers bits sont faux. Ceux-ci ne sont pas
  comptés.
- L'autre séquence de 2²⁰ − 1 bits, qui n'a jamais plus de 14 zéros de suite (clause 5.5), et
  celles à quatre niveaux, comme PRBS13Q, ne sont pas là.
- Elle ne sert ni à la cryptographie ni à obtenir des nombres aléatoires.
- Elle n'envoie et ne reçoit rien : elle ne fait que produire et vérifier les octets. Elle
  vérifie entre 70 et 190 Mo/s, selon la séquence.

## Comment il est testé

- Les séquences sont les mêmes que celles d'un registre à décalage écrit comme le dit la
  recommandation, et que celles de [`comnum-mapping`](https://crates.io/crates/comnum-mapping)
  sur les 3 premiers millions de bits. La période est vérifiée pour toutes.
- Avec des erreurs à des emplacements connus, il compte exactement celles-là, depuis n'importe
  quel point et avec les bits inversés. Avec des bits perdus ou répétés, et aucune autre
  erreur, il n'en compte aucune.
- Il ne se synchronise jamais sur du bruit, sur une autre séquence, ni sur une ligne toujours à
  zéro ou à un.
- Les limites sont les mêmes que celles de SciPy, avec une différence inférieure à 2 × 10⁻⁹.

## Version minimale de Rust prise en charge

Rust 1.88. Le crate ne dépend que de `libm`.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/prbs/discussions) pour
vos questions.

## Licence

[prbs](https://github.com/fernandodilland/prbs) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
