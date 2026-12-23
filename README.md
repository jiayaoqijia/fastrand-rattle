<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fastrand-rattle</h1>

<p align="center">
  <strong>A small, fast random number generator whose every number is a theorem</strong>
  <br />
  The Rust crate <a href="https://github.com/smol-rs/fastrand"><code>fastrand</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20fastrand%202.5.0-1%2C032%2C532%20cases-blue" alt="tested against fastrand 2.5.0: 1,032,532 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/smol-rs/fastrand"><img src="https://img.shields.io/badge/port%20of-fastrand-dea584?logo=rust&amp;logoColor=white" alt="port of: fastrand" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **Not for secrets.** wyrand is fast and predictable: whoever sees a few of its numbers can work out the rest. Never
> use it for keys, tokens, passwords, nonces or anything else that an attacker must not guess.

> [!IMPORTANT]
> **Proved:** every number, character, byte, choice and shuffle, and the seed afterwards, equals a definition over the
> seed. A range gives only numbers inside it, by the crate's method, and panics only if it is empty. `shuffle` gives a
> permutation, and `choose_multiple` takes different places.
> **Only tested:** `f64`, `f64_inclusive` and the global functions, which have no contract.
> **Missing:** `f32` and `f32_inclusive`, and `choice` and `choose_multiple` over iterators: here they take a slice.
> The [whole list](#what-is-missing) is below.
> **Limits:** that a function which may draw another word always ends is not proved, since in theory every word can be
> refused.

fastrand is the small random number generator of the Rust ecosystem: no dependencies, a 64-bit seed, and a few
nanoseconds a number. It is used for tests, simulations, games, load balancing and sampling, wherever the numbers need
to be quick and repeatable rather than secret. Here each function but the floats is proved to give exactly the number
that a short definition gives for its seed, and for the same seed the numbers are the crate's.

```rust
use fastrand::Rng;

let mut rng = Rng::with_seed(42);
let die = rng.u64(1..=6);                    // 1 to 6: the example's `roll` proves it
let coin = rng.bool();
let small = rng.i32(-10..10);
let x = rng.f64();                           // in 0..1, as the tests show
let mut deck = [1u8, 2, 3, 4, 5, 6, 7, 8];
rng.shuffle(&mut deck);                      // the same cards, as `deal` proves
let hand = rng.choose_multiple(&deck, 3);    // three different places
let pick = rng.choice(&deck);

fastrand::seed(7);                           // one generator for each thread
let n = fastrand::usize(..100);
```

| Claim | Basis |
|:--|:--|
| Each number, character, byte, choice and shuffle, and the seed afterwards, is what the definition gives for the seed | **Proved**, for every seed and argument |
| A range gives only numbers inside it, by Lemire's method, and panics only if it is empty | **Proved**, for every type and every kind of range |
| `shuffle` gives a permutation, and `choose_multiple` different places | **Proved** |
| It gives the same numbers as the Rust crate, in 1,032,532 cases, floats included | **Tested** |
| A number takes about as long as with the Rust crate, and a shuffle less. `fill` takes 2.4 times as long | **Measured**, on one machine |
| The numbers are fit for secrets | **No**: they can be predicted |

## Features

- **The crate's numbers.** wyrand, Lemire's method for ranges, the crate's shuffle, reservoir and characters, so that a
  seed gives the same numbers as `fastrand` 2.5.0. The [tests](#tests) compare 1,032,532 cases.
- **Every integer type** from `u8` to `i128`, `usize` and `isize`, with every kind of range: `a..b`, `a..=b`, `..`,
  `a..`, `..b` and `..=b`.
- **Characters**: `char(range)` skips the surrogates, and `alphabetic`, `alphanumeric`, `lowercase`, `uppercase` and
  `digit(base)`.
- **Laws to cite** in your own proofs: a number of a range is inside it, a shuffle is a permutation, the places of
  `choose_multiple` are different.
- **No unsafe code, no axioms, no dependencies** beyond Rattle's standard library.

[rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/fastrand) has
another Rattle program with wyrand, Lemire's method and a shuffle. RustSec lists no advisories for `fastrand`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Bazelisk](https://bazel.build/install/bazelisk) installed as `bazel`,
and [rustup](https://rustup.rs). Rattle has no package manager and no binary release, so the block below builds its
compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/fastrand-rattle.git
cd fastrand-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/fastrand.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/fastrand.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 10 cores. This
library's own proofs take a few minutes more. The example prints

```
die 5 coin true small 4 x 0.0399192379437866
deck [1, 8, 2, 4, 6, 3, 5, 7] hand [1, 8, 2] pick Some(3)
rolls [6, 2, 6, 4, 3] cards [8, 1, 3, 4, 2, 7, 6, 5]
global 77
```

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "fastrand_rattle")
local_path_override(module_name = "fastrand_rattle", path = "../fastrand-rattle")
```

Then add `"@fastrand_rattle//fastrand"` to the `deps` of your target, beside `"@rattle//library/std"`.
[`example`](example) is a whole program with two contracts and their proofs, to start from.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`fastrand/specs`](fastrand/specs), which is plain arithmetic. This is its core:

```
-- wyrand: the seed moves on by a constant, and each word mixes the seed it reached
after k s = (s + k * 0x2d358dccaa6c78a5) % 2 ^ 64
mix x = bit_xor (x * bit_xor x 0x8bb84b93962eacc9 % 2 ^ 64) (x * bit_xor x 0x8bb84b93962eacc9 / 2 ^ 64)
word j s = mix (after (suc j) s)

-- Lemire's method: the number below n is the high half of draw k × n, for the first draw k whose low half isn't below
-- (2 ^ bits - n) % n
Below w n s value state =
    (k : ℕ) × ((j : ℕ) → j < k → low_part w n (draw w j s) < threshold w n)
    × (threshold w n ≤ low_part w n (draw w k s))
    × (value ≡ high_part w n (draw w k s)) × (state ≡ after (cost w * suc k) s)
```

A range of a type whose greatest number is `top` has the ends that `ends top b e` finds from its two bounds, or none if
it is empty. The whole type is a draw cut to it; any other range is its least number plus a number below its length.
A signed range is the same, with the sign bit flipped, so that the order of numbers is the order of places.

```mermaid
flowchart LR
    src["<b>fastrand/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>fastrand/specs</b><br/>words of the seed"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>fastrand/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Its contract says |
|:--|:--|
| `with_seed`, `seed`, `get_seed`, `fork` | The seed is the state; `fork` gives a generator seeded with the next word |
| `u8` to `u128`, `usize` | `Ranged (ends top b e)`: the crate's number for the bounds of the range, and the seed after it. It panics only if `ends` is `None` |
| `i8` to `i128`, `isize` | The same, on places with the sign bit flipped, and the result is the signed number of those bits |
| `bool` | The low bit of the next word is 0 |
| `digit` | `digit_at` of a number below the base, by 32-bit draws; it panics only if the base is 0 or above 36 |
| `alphabetic`, `alphanumeric`, `lowercase`, `uppercase` | The letter at a place below 52, 62 or 26 of the crate's table |
| `char` | The character of the range past the surrogates, which `char_ends` and `CharPicked` define |
| `choice` | `None` and no draw for an empty slice; else the item at a place below the length |
| `shuffle` | `Shuffled`: step i swaps place i with a place below i + 1 |
| `fill` | Byte i is byte i % 8 of word i / 8, little-endian, and the seed moved on by one word per 8 bytes |
| `choose_multiple`, `choose_places` | `Reserved`: the crate's reservoir of places, and the items at those places |

And laws in [`fastrand/specs/Lemmas.antt`](fastrand/specs/Lemmas.antt), which your own proofs can cite:

| Lemma | Says |
|:--|:--|
| `ranged-inside`, `picked-inside` | A number of a range lies between the ends |
| `shuffled-perm` | A shuffle is a permutation of the items |
| `reserved-places` | `choose_multiple` gives `min(n, amount)` places, each below n, none twice |
| `below-lt` | Lemire's number below n is below n |

Every function but the global ones, `Rng::new` and the floats is total in the sense of `#![total]`, or says when it
panics: an empty range, or a base of `digit` that is 0 or above 36. The functions that may draw again say `total_if
{ ⊥ }`, since a proof that they end would need probability.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`fastrand/src`](fastrand/src), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how random the numbers look, and nothing about time.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 863 | 395 | 584 |

Most of the proofs are about three things: that the loop of Lemire's method keeps the draws that it refused, the
reservoir of `choose_multiple`, and the gap of surrogates in `char`.

## Design

**One word at a time.** The state is the seed. Each call adds a constant to it and mixes the result into a word of 64
bits; 32-bit draws take its low half, and 128-bit draws two words, the first one high.

```mermaid
flowchart LR
    s["seed"] --> add["<b>+ 0x2d358dccaa6c78a5</b><br/>the next seed"]
    add --> mul["<b>128-bit product</b><br/>with the seed xor a key"]
    mul --> w["word: low half xor high half"]
    w --> r["<b>range</b><br/>high half of word × n"]
    r -- "low half too small" --> add
    r --> v["number"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class add,mul,r step
    class v done
```

**Ranges without division in the usual case.** The number below n is the high half of word × n. Only when the low half
is below n does the code work out `2^b % n`, and it takes another word while the low half is below that. The contract
names the word that was taken and says that each one before it was refused.

**The crate's order of draws.** `bool` and `digit` take 32-bit draws, as `u8(..)` does in the crate; `choice`,
`shuffle` and the letters take places by 64-bit draws, as `usize` does. The comments in
[`fastrand/src/lib.rt`](fastrand/src/lib.rt) name the call of the crate that each one stands for.

**Signed numbers as places.** Flipping the sign bit turns i8..i128 into the order of u8..u128, so a signed range is an
unsigned one, and the code gives the crate's numbers with the crate's panics.

## API

The interface is the crate's, at version 2.5.0, with the differences below. `Rng` has `with_seed`, `new`, `fork`,
`seed`, `get_seed`, `clone`, a function for each integer type and for `char`, `bool`, `f64`, `f64_inclusive`, `digit`,
the four letter functions, `fill`, `shuffle`, `choice` and `choose_multiple`. The global functions have the same names,
for one generator in each thread.

### What is missing

- **`f32` and `f32_inclusive`**, also as global functions. Rattle has no rounding conversion from an integer to `f32`,
  and going by way of `f64` would round twice and sometimes give another number.
- **`choice` and `choose_multiple` over any iterator.** They take a slice here, and `choose_multiple` needs `T: Copy`.
- **`Debug` and `Default` for `Rng`.**
- `partial_shuffle` is not in 2.5.0, so it isn't here either.

### How it differs

- **The global generator is seeded from the clock and a count of threads.** The crate hashes the time and the thread's
  id. Both seed it the first time that a thread uses it, and both fall back to 0xef6f79ed30ba75a.
- **`choose_places`** is new: the places that `choose_multiple` takes.
- **`char` checks its bounds as characters.** A `char` always is one, but Rattle's clauses don't know that. For real
  characters this changes nothing.

## Use it with an AI model

[`skills/fastrand-rattle`](skills/fastrand-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/fastrand-rattle
/plugin install fastrand-rattle@fastrand-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/fastrand-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Deal a hand of five cards from a shuffled deck, and prove that the hand has five different cards of the deck.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`fastrand/src`](fastrand/src) | The code, with its contracts |
| [`fastrand/specs`](fastrand/specs) | The definition, and laws for callers |
| [`fastrand/proofs`](fastrand/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 1,032,532 cases, and compares each answer and the seed afterwards with what the Rust crate
2.5.0 gave, floats bit by bit. Each case starts from a seed of its own: random ones, small ones, ones near 2⁶⁴ and ones
with leading zeros. Among them are

- for each of the 12 integer types, 40,000 ranges of all six kinds, many with ends at 0, at the greatest number, at the
  middle or next to them, and some that are the whole type;
- 40,000 ranges of characters, many of them next to the surrogates or the ends;
- `bool`, the four letter functions, `digit` in every base, `f64` and `f64_inclusive`, and `fork`, 40,000 times each;
- `shuffle`, `fill`, `choice` and `choose_multiple` on lengths up to 300, with every item, byte and place compared, and
  amounts up to two more than the length.

One more case checks that after `fastrand::seed`, the global functions give what a generator with that seed gives.

To check that the contracts say enough, 18 bugs were planted in the code, one at a time, and the build refused each of
them. In 14 of them it named a goal of a contract that no longer held, or values for which a proof failed: a wrong
constant of wyrand, one refusal too many in Lemire's loop, a range one too short, an unbounded start at 1, the wrong
sign bit, the other value of `bool`, letters of `digit` one off, two wrong places in `shuffle`, a new word every four
bytes in `fill`, a reservoir that replaces at `amount`, a gap of surrogates one too short, no item from a slice of one
in `choice`, and a seed that `get_seed` gives one off. In the other 4 only a proof by hand no longer fitted, which says
less.

## Benchmarks

One call, and the lower the better. `Rust` is `fastrand` 2.5.0, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `u64(..)` | 1.12 ns | 1.23 ns | **0.77 ns** |
| `u32(0..1000)` | 3.00 ns | 3.40 ns | **2.01 ns** |
| `usize(..7)` | 2.77 ns | 2.95 ns | **2.25 ns** |
| `f64()` | 1.87 ns | 2.64 ns | **1.56 ns** |
| `shuffle` of 1,000 items | **2.60 µs** | 4.55 µs | 2.97 µs |
| `fill` of 4,096 bytes | 3.11 µs | 1.28 µs | **0.77 µs** |

These are the best of 75 runs on a shared cloud machine that others were using at the time, and from one run to the
next they varied by up to half, so small differences mean little. `fill` is slower because it writes one byte at a time,
where the crate copies eight. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for passwords or keys?

No. Anyone who sees a few numbers can work out the seed, and with it all the numbers that follow. Use a cryptographic
generator, such as the operating system's.

### Are the numbers the same as the Rust crate's?

For the same seed, yes, for every function here: the tests compare more than a million cases. The global functions
are seeded another way, so their first numbers differ unless you call `seed`.

### Why does a range say `total_if { ⊥ }`?

Lemire's method may refuse a word and take another. Each refusal has a chance of less than n / 2^b, so the loop ends
with probability 1, but there is no bound on how often it runs, and a proof that it ends would need probability. The
numbers it gives are proved all the same.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `fastrand` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //fastrand:fastrand.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/fastrand-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does. That the
numbers can be predicted is known, and is no bug.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

fastrand-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the numbers follow [`fastrand`](https://github.com/smol-rs/fastrand) by Stjepan Glavina and others,
which is under the [MIT](licenses/fastrand/LICENSE-MIT) or the [Apache 2.0](licenses/fastrand/LICENSE-APACHE) license.
The generator is Wang Yi's [wyrand](https://github.com/wangyi-fudan/wyhash), and the method for ranges Daniel Lemire's.
None of them has a part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
