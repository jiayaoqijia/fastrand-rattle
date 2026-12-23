// Copyright 2026 The fastrand-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use fastrand::Rng;

// The number at `from`, and where the next one starts
fn number(data: &[u8], from: usize) -> (u128, usize) {
    let mut i = from;
    let mut value: u128 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u128;
        i += 1;
    }
    (value, i + 1)
}

macro_rules! ranged {
    ($rng:expr, $t:ident, $u:ident, $k:expr, $a:expr, $b:expr) => {{
        let lo = $a as $u as $t;
        let hi = $b as $u as $t;
        let v = match $k {
            0 => $rng.$t(lo..hi),
            1 => $rng.$t(lo..=hi),
            2 => $rng.$t(..),
            3 => $rng.$t(lo..),
            4 => $rng.$t(..hi),
            _ => $rng.$t(..=hi),
        };
        vec![v as $u as u128]
    }};
}

fn answer(op: &[u8], seed: u64, args: &[u128]) -> Vec<u128> {
    let mut rng = Rng::with_seed(seed);
    let a = |i: usize| if i < args.len() { args[i] } else { 0 };
    let (k, x, y) = (a(0), a(1), a(2));
    let mut results = match op {
        b"u8" => ranged!(rng, u8, u8, k, x, y),
        b"i8" => ranged!(rng, i8, u8, k, x, y),
        b"u16" => ranged!(rng, u16, u16, k, x, y),
        b"i16" => ranged!(rng, i16, u16, k, x, y),
        b"u32" => ranged!(rng, u32, u32, k, x, y),
        b"i32" => ranged!(rng, i32, u32, k, x, y),
        b"u64" => ranged!(rng, u64, u64, k, x, y),
        b"i64" => ranged!(rng, i64, u64, k, x, y),
        b"u128" => ranged!(rng, u128, u128, k, x, y),
        b"i128" => ranged!(rng, i128, u128, k, x, y),
        b"usize" => ranged!(rng, usize, usize, k, x, y),
        b"isize" => ranged!(rng, isize, usize, k, x, y),
        b"char" => {
            let lo = char::from_u32(x as u32).unwrap();
            let hi = char::from_u32(y as u32).unwrap();
            let v = match k {
                0 => rng.char(lo..hi),
                1 => rng.char(lo..=hi),
                2 => rng.char(..),
                3 => rng.char(lo..),
                4 => rng.char(..hi),
                _ => rng.char(..=hi),
            };
            vec![v as u128]
        }
        b"bool" => vec![rng.bool() as u128],
        b"alphabetic" => vec![rng.alphabetic() as u128],
        b"alphanumeric" => vec![rng.alphanumeric() as u128],
        b"lowercase" => vec![rng.lowercase() as u128],
        b"uppercase" => vec![rng.uppercase() as u128],
        b"digit" => vec![rng.digit(k as u32) as u128],
        b"f64" => vec![rng.f64().to_bits() as u128],
        b"f64_inclusive" => vec![rng.f64_inclusive().to_bits() as u128],
        b"shuffle" => {
            let mut items: Vec<usize> = (0..k as usize).collect();
            rng.shuffle(&mut items);
            items.iter().map(|&i| i as u128).collect()
        }
        b"fill" => {
            let mut bytes = vec![0u8; k as usize];
            rng.fill(&mut bytes);
            bytes.iter().map(|&b| b as u128).collect()
        }
        b"choice" => {
            let items: Vec<usize> = (0..k as usize).collect();
            vec![match rng.choice(&items) {
                Some(&i) => i as u128,
                None => k,
            }]
        }
        b"choose_multiple" => {
            let items: Vec<usize> = (0..k as usize).collect();
            let chosen = rng.choose_multiple(&items, x as usize);
            let mut all = vec![chosen.len() as u128];
            for &i in chosen.iter() {
                all.push(i as u128);
            }
            all
        }
        b"fork" => vec![rng.fork().get_seed() as u128],
        _ => {
            println!("unknown operation");
            std::process::exit(2);
        }
    };
    results.push(rng.get_seed() as u128);
    results
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed: u64 = 0;
    let mut failed: u64 = 0;

    // The global functions: after `seed`, they give what a generator with that seed gives.
    fastrand::seed(7);
    let mut same = Rng::with_seed(7);
    let globals = [fastrand::u64(..), fastrand::u64(5..100), fastrand::bool() as u64, fastrand::u8(..) as u64];
    let local = [same.u64(..), same.u64(5..100), same.bool() as u64, same.u8(..) as u64];
    if globals == local && fastrand::get_seed() == same.get_seed() {
        passed += 1;
    } else {
        failed += 1;
        println!("wrong: the global functions");
    }

    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let mut end = from;
        while data[end] != b' ' {
            end += 1;
        }
        let op = &data[from..end];
        let (seed, mut at) = number(&data, end + 1);
        let mut args = Vec::new();
        while data[at] != b':' {
            let (v, next) = number(&data, at);
            args.push(v);
            at = next;
        }
        // After the colon
        at += 2;
        let results = answer(op, seed as u64, &args);
        let mut same = true;
        let mut i = 0;
        loop {
            let (expected, next) = number(&data, at);
            same = same && i < results.len() && expected == results[i];
            i += 1;
            at = next;
            if data[next - 1] == b'\n' {
                break;
            }
        }
        if same && i == results.len() {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}: {:?}", line, results);
            }
        }
        from = at;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
