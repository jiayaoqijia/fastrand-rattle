# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives what a definition over the seed says.** The generator is wyrand: word j of a seed s is
`mix (s + (j + 1) × 0x2d358dccaa6c78a5 mod 2⁶⁴)`. Every number, bool, letter, digit, character, byte of `fill`, place of
`choice`, step of `shuffle` and place of `choose_multiple` is stated in terms of these words, and so is the seed
afterwards. The definitions are in [`fastrand/specs/Lib.antt`](fastrand/specs/Lib.antt), and the contracts in
[`fastrand/src/lib.rt`](fastrand/src/lib.rt).

**A range gives a number inside it, by the crate's method, and panics only if it is empty.** For a range that is not the
whole type, the crate takes words until one passes Lemire's test, and the number is the high half of word × n. The
contract names the word that is taken and says that every word before it failed the test. The whole range of a type is
the word itself, cut to the type. `ranged-inside` and `picked-inside` in
[`fastrand/specs/Lemmas.antt`](fastrand/specs/Lemmas.antt) put the number between the ends.

**`shuffle` gives a permutation**: `shuffled-perm`. **`choose_multiple` gives as many places as asked for, or all of
them if there are fewer, each below the length and none twice**: `reserved-places`, and the items are the ones at
those places.

**They never panic**, but for an empty range and a base of `digit` that is 0 or above 36. That they always end is not
proved for the functions that may take another word, since a word can fail Lemire's test again and again. That
happens with a probability that shrinks to 0, but a proof needs more than that.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the numbers good enough for secrets? | No. wyrand is fast and predictable: anyone who sees a few numbers can work out the next ones. Use a cryptographic generator for keys, tokens and anything else secret |
| Is a range free of bias? | Lemire's method leaves none beyond that of the words: of the 2^b values of a word, each number below n gets exactly ⌊2^b / n⌋ of those that pass. That is his theorem, and it is not proved here |
| Are the numbers random enough for a simulation? | Nothing. wyrand passes the common test suites, but that is outside the proof |
| Are `f64` and `f64_inclusive` right? | They are bit for bit those of the Rust crate in every test. They have no contract, and are marked `#[partial]` |
| Do the global functions work? | They are partial and read the clock. A test checks that after `seed` they give what a generator with that seed gives |
| Do the functions that may draw again always end? | Nothing. See above |
| Is the rounding in `f64` the one of IEEE 754? | It is Rattle's rounding conversion, and the tests compare it with Rust's |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions** in [`fastrand/specs`](fastrand/specs).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
