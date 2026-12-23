# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `fastrand`

By Stjepan Glavina and the crate's other authors, under the [MIT](licenses/fastrand/LICENSE-MIT) or the [Apache
2.0](licenses/fastrand/LICENSE-APACHE) license.

| Files | Follow |
|:--|:--|
| `fastrand/src/lib.rt` | `src/lib.rs` of version 2.5.0: the interface, the generator, the method for ranges and its order of draws, the shuffle, the reservoir of `choose_multiple`, the characters and the floats, so that the numbers are the same |
| `fastrand/src/global_rng.rt` | `src/global_rng.rs`: the global functions, `Rng::new` and the seeds 0xef6f79ed30ba75a and 0x4d595df4d0f33173 |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## wyrand

The generator is Wang Yi's wyrand, from [wyhash](https://github.com/wangyi-fudan/wyhash), which is released into the
public domain. Its two constants come by way of the crate.

## The method for ranges

The crate draws a number below n by Daniel Lemire's method, from "Fast Random Integer Generation in an Interval", ACM
Transactions on Modeling and Computer Simulation 29 (2019). Only the idea is used.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
