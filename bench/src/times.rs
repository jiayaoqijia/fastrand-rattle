// Copyright 2026 The fastrand-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `fastrand`, with which it compares: see README.md. It uses only
// calls that both have.

use fastrand::Rng;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 25;
const CALLS: u64 = 1_000_000;

fn report(name: &str, best: u64, calls: u64) {
    let hundredths = best * 100 / calls;
    println!("{:<16} {:>6}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

pub fn all() {
    let mut rng = Rng::with_seed(20261223);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..CALLS {
            black_box(rng.u64(..));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("u64(..)", best, CALLS);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..CALLS {
            black_box(rng.u32(0..black_box(1000)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("u32(0..1000)", best, CALLS);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..CALLS {
            black_box(rng.usize(..black_box(7)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("usize(..7)", best, CALLS);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..CALLS {
            black_box(rng.f64());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f64()", best, CALLS);

    let mut items: Vec<u32> = (0..1000).collect();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..100 {
            rng.shuffle(&mut items);
            black_box(&items);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("shuffle(1000)", best, 100);

    let mut bytes = vec![0u8; 4096];
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..100 {
            rng.fill(&mut bytes);
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("fill(4096)", best, 100);
}
