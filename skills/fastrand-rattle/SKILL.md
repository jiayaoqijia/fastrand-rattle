---
name: fastrand-rattle
description: "Use fastrand-rattle, a proved port of the Rust crate fastrand for Rattle. Use when Rattle code (.rt files) needs random numbers that are fast and repeatable from a seed (simulations, tests, games, sampling, shuffling), when porting Rust code that uses `fastrand`, or when a proof has to say what a random choice can be. Never for keys, tokens or other secrets."
license: GPL-3.0-only
---

# fastrand-rattle

A small generator with a 64-bit seed (wyrand), and functions for ranges, shuffles and choices. For the same seed it
gives the numbers that the Rust crate `fastrand` 2.5.0 gives. The contracts are proved, so your own proofs can build on
them. **It is predictable, so never use it for secrets.**

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `fastrand-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/fastrand-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "fastrand_rattle")
   local_path_override(module_name = "fastrand_rattle", path = "../fastrand-rattle")
   ```

3. Add `"@fastrand_rattle//fastrand"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with two contracts and their proofs. Copy from it, since every build of
the library checks it.

## Call it

```rattle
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

- **`choice` and `choose_multiple` take a slice**, where the crate takes any iterator. `choose_multiple` needs `T:
  Copy`, and `choose_places` gives the places themselves.
- **There is no `f32` and no `f32_inclusive`.** Rattle has no rounding conversion from an integer to `f32` yet.
- **Ranges panic if they are empty**, as in the crate: `rng.u8(5..5)` does.
- **The global functions are partial**: they read the clock the first time a thread uses one.

## Prove with it

`Rattle.fastrand.specs` has the definitions. A proof sees a `Rng` as its seed, a number below 2⁶⁴.

| Word | Meaning |
|:--|:--|
| `word j s` | Word j that the seed s gives, from 0 |
| `after k s` | The seed after k words |
| `Below w n s value state` | `value` is the number below n that Lemire's method gives from s, with words of `w` (`w32`, `w64`, `w128`), and `state` the seed after it |
| `ends top b e` | The least and greatest number of a range with bounds b and e, for a type whose greatest number is `top`, or `None` if it is empty |
| `Ranged p w top s value state` | `value` is what a range with ends p gives |
| `Shuffled n l s l' s'` | The steps of `shuffle` on a list of length n |
| `Reserved amount n s places state` | The places that `choose_multiple` takes |

`Rattle.fastrand.specs.Lemmas` has the laws to cite:

| Lemma | Says |
|:--|:--|
| `ranged-inside` | A number of a range that isn't empty lies between its ends |
| `picked-inside` | The same, for the ends themselves |
| `below-lt` | A number below n is below n |
| `shuffled-perm` | `shuffle` gives a permutation (`Perm` of `std.List.Permutation`) |
| `reserved-places` | As many places as asked for, or n, each below n, none twice (`AllBelow`, `Distinct`) |

A function that calls a range or `shuffle` should say `total_if { ⊥ }` and `panics_only_if { ⊥ }` (or a condition),
since their callees may draw again and that they end is not proved. The example's `roll` shows the whole pattern:

```rattle
pub fn roll(rng: &mut Rng) -> u64
    total_if { ⊥ }
    panics_only_if { ⊥ }
    ensures { (1 ≤ result) × (result ≤ 6) }
{
    rng.u64(1..=6)
}
```
