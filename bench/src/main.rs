// Copyright 2026 The fst-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use fst::{Map, MapBuilder};

pub(crate) fn build(keys: &Vec<Vec<u8>>) -> Vec<u8> {
    let mut b = MapBuilder::new();
    let mut i: u64 = 0;
    for k in keys {
        let _ = b.insert(k, i);
        i += 1;
    }
    b.into_inner()
}

pub(crate) fn open(bytes: Vec<u8>) -> Map {
    match Map::new(bytes) {
        Ok(m) => m,
        Err(_) => panic!("the builder's bytes do not open"),
    }
}

pub(crate) fn get(m: &Map, k: &[u8]) -> u64 {
    m.get(k).unwrap_or(0)
}

pub(crate) fn walk(m: &Map) -> u64 {
    let mut s = m.stream();
    let mut n: u64 = 0;
    while let Some((_, v)) = s.next(m) {
        n = n.wrapping_add(v);
    }
    n
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    times::all(&path);
}
