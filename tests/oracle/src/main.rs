// Copyright 2026 The fastrand-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `fastrand` 2.5.0.
//!
//! A case is a line `OP SEED ARGS : RESULTS`, all numbers in base 10. Each starts from `Rng::with_seed(SEED)`, and the
//! last result is the seed after the call. A signed number is given by its bits, a float by its bits, a character by
//! its scalar. A range is a kind K and two ends A and B: K is 0 for `A..B`, 1 `A..=B`, 2 `..`, 3 `A..`, 4 `..B`, 5
//! `..=B`. Only ranges that aren't empty are written, since an empty one panics. The operations are:
//!
//! - `u8` `i8` `u16` `i16` `u32` `i32` `u64` `i64` `u128` `i128` `usize` `isize` `char`: K A B, a number of the range
//! - `bool`, `alphabetic`, `alphanumeric`, `lowercase`, `uppercase`, `f64`, `f64_inclusive`: no arguments
//! - `digit` BASE
//! - `shuffle` N: the items 0..N afterwards
//! - `fill` N: N bytes
//! - `choice` N: the place chosen of 0..N, or N if there is none
//! - `choose_multiple` N AMOUNT: how many, then the items chosen of 0..N
//! - `fork`: the new generator's seed

use std::io::Write;

/// Its own numbers, apart from the crate's, so that the cases don't depend on what they test
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// A number of `bits` bits, often near an end or small
    fn edge(&mut self, bits: u32) -> u128 {
        let mask = if bits == 128 { u128::MAX } else { (1u128 << bits) - 1 };
        let wide = ((self.next() as u128) << 64) | self.next() as u128;
        match self.below(8) {
            0 => 0,
            1 => mask,
            2 => mask >> 1,
            3 => (mask >> 1) + 1,
            4 => self.below(10) as u128,
            5 => mask - self.below(10) as u128,
            6 => (wide & mask) >> self.below(bits as u64),
            _ => wide & mask,
        }
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
    count: u64,
}

impl Cases {
    fn case(&mut self, op: &str, seed: u64, args: &[u128], results: &[u128], rng: &fastrand::Rng) {
        write!(self.out, "{} {}", op, seed).unwrap();
        for a in args {
            write!(self.out, " {}", a).unwrap();
        }
        write!(self.out, " :").unwrap();
        for r in results {
            write!(self.out, " {}", r).unwrap();
        }
        writeln!(self.out, " {}", rng.get_seed()).unwrap();
        self.count += 1;
    }
}

/// The ends as a range of kind `k`, and whether it isn't empty, for a type of `bits` bits, as numbers in order
fn usable(k: u64, a: u128, b: u128, top: u128) -> bool {
    match k {
        0 => a < b,
        1 => a <= b,
        2 => true,
        3 => true,
        4 => b > 0,
        5 => true,
        _ => a <= top && b <= top,
    }
}

macro_rules! ranged {
    ($c:expr, $r:expr, $seed:expr, $t:ident, $u:ident, $bits:expr, $signed:expr) => {{
        let k = $r.below(6);
        let x = $r.edge($bits);
        let y = $r.edge($bits);
        // As places in order: the bits, with the sign bit flipped for a signed type
        let flip = if $signed { 1u128 << ($bits - 1) } else { 0 };
        let (a, b) = if (x ^ flip) <= (y ^ flip) { (x, y) } else { (y, x) };
        if usable(k, a ^ flip, b ^ flip, u128::MAX) {
            let lo = a as $u as $t;
            let hi = b as $u as $t;
            let mut rng = fastrand::Rng::with_seed($seed);
            let v = match k {
                0 => rng.$t(lo..hi),
                1 => rng.$t(lo..=hi),
                2 => rng.$t(..),
                3 => rng.$t(lo..),
                4 => rng.$t(..hi),
                _ => rng.$t(..=hi),
            };
            $c.case(stringify!($t), $seed, &[k as u128, a, b], &[v as $u as u128], &rng);
        }
    }};
}

/// A character, often near the surrogates or the ends
fn scalar(r: &mut Random) -> u32 {
    let picks = [0, 1, 0xd7fe, 0xd7ff, 0xe000, 0xe001, 0x10fffe, 0x10ffff, 0x7f, 0x80];
    let x = if r.below(3) == 0 { picks[r.below(10) as usize] } else { r.below(0x110000) as u32 };
    if (0xd800..0xe000).contains(&x) { x - 0x800 } else { x }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut c = Cases { out: std::io::BufWriter::new(std::fs::File::create(&path).unwrap()), count: 0 };
    let mut r = Random(20261223);
    for round in 0..40_000u32 {
        let seed = match round % 4 {
            0 => r.next(),
            1 => round as u64,
            2 => u64::MAX - round as u64,
            _ => r.next() >> r.below(64),
        };
        ranged!(c, r, seed, u8, u8, 8, false);
        ranged!(c, r, seed, i8, u8, 8, true);
        ranged!(c, r, seed, u16, u16, 16, false);
        ranged!(c, r, seed, i16, u16, 16, true);
        ranged!(c, r, seed, u32, u32, 32, false);
        ranged!(c, r, seed, i32, u32, 32, true);
        ranged!(c, r, seed, u64, u64, 64, false);
        ranged!(c, r, seed, i64, u64, 64, true);
        ranged!(c, r, seed, u128, u128, 128, false);
        ranged!(c, r, seed, i128, u128, 128, true);
        ranged!(c, r, seed, usize, usize, 64, false);
        ranged!(c, r, seed, isize, usize, 64, true);

        // Characters, whose ends skip the surrogates
        let k = r.below(6);
        let (x, y) = (scalar(&mut r), scalar(&mut r));
        let (a, b) = if x <= y { (x, y) } else { (y, x) };
        let (ca, cb) = (char::from_u32(a).unwrap(), char::from_u32(b).unwrap());
        let fine = match k {
            0 => a < b,
            4 => b > 0,
            _ => true,
        };
        if fine {
            let mut rng = fastrand::Rng::with_seed(seed);
            let v = match k {
                0 => rng.char(ca..cb),
                1 => rng.char(ca..=cb),
                2 => rng.char(..),
                3 => rng.char(ca..),
                4 => rng.char(..cb),
                _ => rng.char(..=cb),
            };
            c.case("char", seed, &[k as u128, a as u128, b as u128], &[v as u128], &rng);
        }

        let mut rng = fastrand::Rng::with_seed(seed);
        let v = rng.bool();
        c.case("bool", seed, &[], &[v as u128], &rng);
        for (name, which) in [("alphabetic", 0), ("alphanumeric", 1), ("lowercase", 2), ("uppercase", 3)] {
            let mut rng = fastrand::Rng::with_seed(seed);
            let v = match which {
                0 => rng.alphabetic(),
                1 => rng.alphanumeric(),
                2 => rng.lowercase(),
                _ => rng.uppercase(),
            };
            c.case(name, seed, &[], &[v as u128], &rng);
        }
        let base = 1 + r.below(36) as u32;
        let mut rng = fastrand::Rng::with_seed(seed);
        let v = rng.digit(base);
        c.case("digit", seed, &[base as u128], &[v as u128], &rng);
        let mut rng = fastrand::Rng::with_seed(seed);
        let v = rng.f64();
        c.case("f64", seed, &[], &[v.to_bits() as u128], &rng);
        let mut rng = fastrand::Rng::with_seed(seed);
        let v = rng.f64_inclusive();
        c.case("f64_inclusive", seed, &[], &[v.to_bits() as u128], &rng);

        let size = if r.below(4) == 0 { 300 } else { 12 };
        let n = r.below(size) as usize;
        let mut items: Vec<usize> = (0..n).collect();
        let mut rng = fastrand::Rng::with_seed(seed);
        rng.shuffle(&mut items);
        let all: Vec<u128> = items.iter().map(|&x| x as u128).collect();
        c.case("shuffle", seed, &[n as u128], &all, &rng);

        let mut bytes = vec![0u8; n];
        let mut rng = fastrand::Rng::with_seed(seed);
        rng.fill(&mut bytes);
        let all: Vec<u128> = bytes.iter().map(|&x| x as u128).collect();
        c.case("fill", seed, &[n as u128], &all, &rng);

        let mut rng = fastrand::Rng::with_seed(seed);
        let v = rng.choice(0..n).unwrap_or(n);
        c.case("choice", seed, &[n as u128], &[v as u128], &rng);

        let amount = r.below(n as u64 + 3) as usize;
        let mut rng = fastrand::Rng::with_seed(seed);
        let chosen = rng.choose_multiple(0..n, amount);
        let mut all = vec![chosen.len() as u128];
        all.extend(chosen.iter().map(|&x| x as u128));
        c.case("choose_multiple", seed, &[n as u128, amount as u128], &all, &rng);

        let mut rng = fastrand::Rng::with_seed(seed);
        let forked = rng.fork();
        c.case("fork", seed, &[], &[forked.get_seed() as u128], &rng);
    }
    c.out.flush().unwrap();
    println!("{} cases", c.count);
}
