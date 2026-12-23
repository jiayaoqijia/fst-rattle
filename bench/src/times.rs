// Copyright 2026 The fst-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `fst`, with which it compares: see README.md. `main.rs` on
// each side gives `build`, `open`, `get` and `walk`.

use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 7;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<12} {:>12}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The words of the file, one on a line and in order, or made-up keys if there is no file.
fn words(path: &str) -> Vec<Vec<u8>> {
    let mut all: Vec<Vec<u8>> = Vec::new();
    if let Ok(text) = std::fs::read(path) {
        let mut word: Vec<u8> = Vec::new();
        for &b in &text {
            if b == b'\n' {
                if !word.is_empty() {
                    all.push(word);
                }
                word = Vec::new();
            } else {
                word.push(b);
            }
        }
        if !all.is_empty() {
            return all;
        }
    }
    let mut i: u64 = 0;
    while i < 100000 {
        let mut k: Vec<u8> = Vec::new();
        k.push(b'k');
        let mut d: u64 = 100000000;
        while d > 0 {
            k.push(b'0' + ((i * 37 / d) % 10) as u8);
            d /= 10;
        }
        all.push(k);
        i += 1;
    }
    all
}

pub fn all(path: &str) {
    let keys = words(path);
    let mut raw: usize = 0;
    for k in &keys {
        raw += k.len();
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        bytes = crate::build(black_box(&keys));
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} keys of {} bytes in all; the map has {} bytes", keys.len(), raw, bytes.len());
    report("build/key", best, keys.len());

    let map = crate::open(bytes);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut sum: u64 = 0;
        for k in &keys {
            sum = sum.wrapping_add(crate::get(&map, black_box(k)));
        }
        black_box(sum);
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("get/key", best, keys.len());

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(crate::walk(&map));
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("stream/key", best, keys.len());
}
