// Copyright 2026 The polyval-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crates `polyval` and `ghash`, with which it compares: see
// README.md. `crate::api` names the types: the port's, or thin wrappers of the Rust crates with the port's signatures.

use crate::api::{GHash, Polyval};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 25;

fn report(name: &str, best: u64, bytes: u64) {
    // Nanoseconds for each 16-byte block, in hundredths
    let hundredths = best * 1600 / bytes;
    println!("{:<22} {:>6}.{:02} ns a block", name, hundredths / 100, hundredths % 100);
}

pub fn all() {
    let key = [0x25u8, 0x62, 0x93, 0x47, 0x58, 0x92, 0x42, 0x76, 0x1d, 0x31, 0xf8, 0x26, 0xba, 0x4b, 0x75, 0x7b];
    let mut data = vec![0u8; 16384];
    let mut i = 0;
    while i < data.len() {
        data[i] = (i * 37 + 11) as u8;
        i += 1;
    }
    let mut blocks = vec![[0u8; 16]; 1024];
    let mut b = 0;
    while b < 1024 {
        blocks[b].copy_from_slice(&data[16 * b..16 * b + 16]);
        b += 1;
    }

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..20 {
            let mut h = Polyval::new(&key);
            h.update(black_box(&blocks));
            black_box(h.finalize());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("POLYVAL 16 KiB", best, 20 * 16384);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..20 {
            let mut h = Polyval::new(&key);
            h.update_padded(black_box(&data[..16383]));
            black_box(h.finalize());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("POLYVAL padded 16 KiB", best, 20 * 16384);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..20 {
            let mut h = GHash::new(&key);
            h.update(black_box(&blocks));
            black_box(h.finalize());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("GHASH 16 KiB", best, 20 * 16384);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..2000 {
            let mut h = GHash::new(black_box(&key));
            h.update(black_box(&blocks[..1]));
            black_box(h.finalize());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("GHASH key and 1 block", best, 2000 * 16);
}
