// Copyright 2026 The fst-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use fst::{IntoStreamer, Map, MapBuilder, Streamer};

pub(crate) fn build(keys: &Vec<Vec<u8>>) -> Vec<u8> {
    let mut b = MapBuilder::memory();
    for (i, k) in keys.iter().enumerate() {
        let _ = b.insert(k, i as u64);
    }
    b.into_inner().unwrap()
}

pub(crate) fn open(bytes: Vec<u8>) -> Map<Vec<u8>> {
    Map::new(bytes).unwrap()
}

pub(crate) fn get(m: &Map<Vec<u8>>, k: &[u8]) -> u64 {
    m.get(k).unwrap_or(0)
}

pub(crate) fn walk(m: &Map<Vec<u8>>) -> u64 {
    let mut s = m.into_stream();
    let mut n: u64 = 0;
    while let Some((_, v)) = s.next() {
        n = n.wrapping_add(v);
    }
    n
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    times::all(&path);
}
