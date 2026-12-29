# prbs

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![crates.io downloads](https://img.shields.io/crates/d/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![docs.rs](https://img.shields.io/docsrs/prbs?style=social&logo=docsdotrs)](https://docs.rs/prbs)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prbs/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prbs/actions/workflows/ci.yml)

Die pseudozufälligen Muster zum Testen eines Kabels, eines Funkgeräts oder einer seriellen
Schnittstelle und ein Prüfer, der die falsch ankommenden Bits zählt.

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

Eine Seite sendet ein Muster, das zufällig aussieht, aber bekannt ist, und die andere
vergleicht. Der schwierige Teil ist der Prüfer. Der einfache sagt jedes Bit aus den zuvor
angekommenen voraus und zählt deshalb jeden Fehler dreimal: Bei 440 falschen Bits unter
400.000 meldet er 1.314. Dieser hier sieht sie sich nur an, um die Stelle zu finden, und
erzeugt das Muster dann selbst.

Er braucht die Standardbibliothek nicht und reserviert keinen Speicher.

## Verwendung

```sh
cargo add prbs
```

- `Generator` liefert Bits oder füllt Bytes. `advance` überspringt beliebig viele Bits auf
  einmal.
- `Checker` nimmt Bytes mit `push` oder Bits mit `push_bit` entgegen. Er kann an jeder Stelle
  des Musters beginnen, und die Bytes müssen nicht ausgerichtet sein.
- `count()` liefert die verglichenen Bits, die Fehler und wie oft einige Bits (`slips`) oder
  das Muster (`losses`) verloren gingen.
- `count().upper_bound(0.95)` ist die höchste Fehlerrate, die das Ergebnis zulässt. Eine
  Million Bits ohne Fehler heißt nicht, dass es keine gibt: Es heißt weniger als 3 pro Million.
- `state()` sagt auch, ob die Bits invertiert ankommen, etwa wenn zwei Adern vertauscht sind.

| | Polynom | |
|---|---|---|
| `PRBS7` | x⁷ + x⁶ + 1 | |
| `PRBS9` | x⁹ + x⁵ + 1 | O.150, 5.1 |
| `PRBS11` | x¹¹ + x⁹ + 1 | O.150, 5.2 |
| `PRBS15` | x¹⁵ + x¹⁴ + 1 | O.150, 5.3, invertiert |
| `PRBS20` | x²⁰ + x³ + 1 | O.150, 5.4 |
| `PRBS23` | x²³ + x¹⁸ + 1 | O.150, 5.6, invertiert |
| `PRBS29` | x²⁹ + x²⁷ + 1 | O.150, 5.7, invertiert |
| `PRBS31` | x³¹ + x²⁸ + 1 | O.150, 5.8, invertiert |

`PRBS7` steht nicht in [ITU-T O.150](https://www.itu.int/rec/T-REC-O.150/en), aber fast alle
Geräte haben es.

## Bevor du es verwendest

- Das erste Bit ist das höchstwertige jedes Bytes. Sendet deine Schnittstelle das
  niederwertigste zuerst, nimm `u8::reverse_bits`.
- Nicht alle Geräte invertieren die Muster, die die Empfehlung invertiert. Dafür gibt es
  `Pattern::PRBS31.inverse()`, und der Prüfer akzeptiert beide.
- **Zum Start braucht er etwa 100 Bits hintereinander ohne Fehler.** Mit PRBS31 brauchte er in
  der Hälfte der Fälle 95 Bits auf einer sauberen Leitung, 1.900 bei 5 % Fehlern und 165.000
  bei 10 %. Was davor kommt, steht in `skipped`.
- **Gehen auf einer Leitung, die auch Fehler hat, Bits verloren, kann er einige falsche
  zählen**, und zwar ab den verlorenen Bits, bis etwa 100 richtig ankommen. Mit PRBS31 brachte
  jeder Verlust im Mittel 3 zusätzlich bei einem falschen Bit unter 1.000 und 44 bei einem
  unter 100. Auf einer Leitung ohne andere Fehler keine.
- Das Muster gilt als verloren, wenn ein Viertel der letzten 4.096 Bits falsch ist. Diese
  werden nicht gezählt.
- Das andere Muster mit 2²⁰ − 1 Bits, das nie mehr als 14 Nullen am Stück hat (Abschnitt 5.5),
  und die mit vier Pegeln, etwa PRBS13Q, gibt es hier nicht.
- Er ist weder für Kryptografie noch zum Erzeugen von Zufallszahlen gedacht.
- Er sendet und empfängt nichts: Er erzeugt und prüft nur die Bytes. Er prüft je nach Muster
  zwischen 70 und 190 MB/s.

## Wie es getestet wird

- Die Muster stimmen mit denen eines Schieberegisters überein, das so geschrieben ist, wie es
  die Empfehlung sagt, und in den ersten 3 Millionen Bits mit denen von
  [`comnum-mapping`](https://crates.io/crates/comnum-mapping). Die Periode wird bei allen
  geprüft.
- Bei Fehlern an bekannten Stellen zählt er genau diese, von jeder Stelle aus und auch mit
  invertierten Bits. Bei verlorenen oder wiederholten Bits und keinen anderen Fehlern zählt er
  keinen.
- Er rastet nie auf Rauschen, auf einem anderen Muster oder auf einer Leitung ein, die immer
  null oder eins ist.
- Die Grenzen stimmen mit denen von SciPy überein, mit einer Abweichung unter 2 × 10⁻⁹.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hängt nur von `libm` ab.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/prbs/discussions) für
Fragen.

## Lizenz

[prbs](https://github.com/fernandodilland/prbs) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
