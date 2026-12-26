# qthe

[![ci](https://github.com/SuperInstance/qthe/actions/workflows/ci.yml/badge.svg)](https://github.com/SuperInstance/qthe/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

## Install

```sh
cargo add qthe
```

or in Cargo.toml:

```toml
[dependencies]
qthe = "2.0.0"
```

Latest release: **2.0.0** — [docs.rs](https://docs.rs/qthe) · [source](https://github.com/SuperInstance/qthe) · [version history](#version-history)

## Version history

| Version | Released | What changed |
|---|---|---|
| 2.0.0 | see crates.io | `Ask` counts each voice once. Before, a repeated answer counted twice, so do not use `Ask` from 1.0.0 or 1.0.1. |
| 1.0.1 | 2026-12-25 | README only. |
| 1.0.0 | 2026-12-25 | Released 2026-12-25. |


**Votes that know when they are settled.**

One byte holds a weight: six bits say how much, two bits say which way. **Ground** is nothing, **Attract** is for, **Repel** is against. And there is a fourth, the Looking Glass: **Abstain**, *not known yet*.

Most code turns "I don't know" into a zero, and from then on nobody can tell the two apart. Here a missing voice stays missing. A vote has two numbers, the balance and the doubt, and when the balance is larger than the doubt, no missing voice can change the outcome. Then you may stop asking.

```rust
use qthe::{tally, Cell, Timbre::{Abstain, Attract, Repel}};

let weights = [Cell::signed(40), Cell::signed(-25), Cell::signed(10)];

// The third is missing. 40 against 25 leaves 15, and 10 cannot turn that.
assert_eq!(tally(&weights, &[Attract, Attract, Abstain]).verdict(), Attract);

// If the first is missing, everything is open.
assert_eq!(tally(&weights, &[Abstain, Attract, Repel]).verdict(), Abstain);
```

```toml
[dependencies]
qthe = { git = "https://github.com/SuperInstance/qthe" }
```

### Asking as little as possible

May this order ship? Some of the services that know are slow, and one is down.

```rust
use qthe::{Ask, Cell, Timbre::{Abstain, Attract, Repel}};

let checks = ["payment", "stock", "address"];
let weights = [Cell::signed(1); 3];
let mut voices = [Abstain; 3];

// All must say yes, so the balance has to rise above 2.
let mut ask = Ask::new(&weights, &mut voices).with_bar(2);

while let Some(who) = ask.next() {
    let answer = match checks[who] {
        "stock" => Repel,  // sold out
        _ => Attract,
    };
    ask.hear(who, answer);
}
assert_eq!(ask.vote().verdict(), Repel);
assert!(ask.missing().eq([2])); // the address was never asked for
```

An answer may come late, come twice or be corrected: `hear` it again. The latest counts, once.

Whole numbers only, no allocation, no dependencies. In C it is one file: [`c/qthe.h`](c/qthe.h).

## What it can do

597 handwritten digits, each 8 by 8 pixels, read by 45 small votes. Some pixels are missing (`cargo run --release --example digits`):

| Pixels missing, of 64 | Certain | Certain, but not what all pixels would say | A best guess that is not what all pixels would say |
|---|---|---|---|
| 1 | 94.8% | **0** | 1.2% |
| 4 | 81.2% | **0** | 4.5% |
| 8 | 62.6% | **0** | 6.9% |
| 16 | 23.1% | **0** | 12.4% |
| 32 | 0% | **0** | 21.8% |

The zeros are not luck. They follow from the arithmetic, and the tests try every way to fill in what is missing.

The other way round: look at one pixel at a time, and stop when certain. In a random order that takes 54 of the 64 on average. Asking for the heaviest pixel that still matters takes **31**, for the same answers. Where each look costs something (a sensor that has to wake up, a question to a slow service, a radio message), that is half the cost.

**Certain does not mean right.** It means that the missing pixels cannot change what this reader says. The reader itself is right about 93.1% of these digits.

## What is in it

| | |
|---|---|
| `Cell` | The byte: which way, and 0 to 63 |
| `Timbre` | The four ways, and how one goes through another |
| `tally`, `Vote` | Balance, doubt and verdict |
| `Ask` | One vote that names whom to ask next, and stops when settled |

A verdict is one of the same four ways, so votes can feed votes.

## Where it stops being good

- **Votes on votes are safe, not sharp.** A settled answer is still never wrong. But two votes that wait for the same missing voice are taken to be independent, so some answers stay open without need. In 4,000 small random cases 1,637 were settled and 348 were open that did not have to be.
- **It cares about the worst case.** If the missing voices are probably like the others, statistics can stop sooner, with a small risk. This takes no risk and waits longer.
- **Keeping the doubt costs time.** On one core of a shared cloud machine it adds up 0.8 billion weights a second, and a plain product of bytes without doubt 4.5 billion.

## Is this new?

The idea is not. A sum with an upper and a lower end is interval arithmetic, and the four ways are Kleene's three-valued logic with weights. In the study of elections it is called a *necessary winner* ([Konczak and Lang, 2005](https://www.lamsade.dauphine.fr/~lang/papers/konlan05a.pdf)), and in machine learning a *sufficient reason* ([a fast way for linear classifiers](https://arxiv.org/abs/2008.05803)). What we add is a small, exact, one-byte form of it, for devices without floating point, checked against every completion.

## The first version

This repo began in September 2026 as *Quilt-Ternary Hyper-Embeddings*. It grew to over 700 files. All of it is in [`first/`](first/), as it was, with its experiments, its receipts and its tavern.

[docs/VERDICT.md](docs/VERDICT.md) says what we kept, what we left behind, and why.

## License

MIT. `data/digits.bin` is made from the [Optical Recognition of Handwritten Digits](https://doi.org/10.24432/C50P49) data set by E. Alpaydin and C. Kaynak (UCI, CC BY 4.0), by way of scikit-learn. [`data/make_digits.py`](data/make_digits.py) shows how.
