// Copyright 2026 The fst-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `fst` 0.4.7.
//!
//! Each line is a letter and fields split by spaces. Bytes are written in hexadecimal, and `.` stands for none.
//!
//! - `m N` starts a map of N keys, given by N lines `k KEY VALUE` in order. `x N` starts a set the same way, with
//!   value 0 and keys that may repeat. Then come `b BYTES`, the bytes the crate wrote, and questions about them:
//!   `g KEY V` the value of a key or `-`, `s COUNT DIGEST` the whole stream, and `r LO KIND HI KIND COUNT DIGEST` a
//!   range, where KIND is 0 for no bound, 1 for `ge` or `le` and 2 for `gt` or `lt`.
//! - `e N` starts a map's builder that is given N lines `i KEY VALUE CODE` in any order, with what the crate's
//!   `insert` answered: 0 for Ok, 1 for DuplicateKey, 2 for OutOfOrder. Then `b BYTES` as above.
//! - `d BYTES` is a damaged buffer. Then `n CODE` says what `Map::new` answered: 0 Ok, 1 Version, 2 Format, 3 another
//!   error, and 8 for a buffer of version 1 or 2, which this port refuses with `Version`. Then `l KEY` lines give keys
//!   to look up in it, without answers: what counts is that each lookup ends with one.
//!
//! The digest of a stream mixes the length and bytes of each key and its value, as `mix` does it.

use fst::{IntoStreamer, Map, MapBuilder, SetBuilder, Streamer};
use std::io::Write;
use std::path::PathBuf;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    /// A value of random size: often 0 or small, sometimes up to 2^64 - 1.
    fn value(&mut self) -> u64 {
        match self.below(4) {
            0 => 0,
            1 => self.below(300),
            2 => self.next() >> self.below(64),
            _ => self.next(),
        }
    }

    /// A key from a small alphabet, so that keys share prefixes and suffixes, or from all bytes.
    fn key(&mut self, len: u64, wide: bool) -> Vec<u8> {
        let n = self.below(len + 1);
        (0..n).map(|_| if wide { self.below(256) as u8 } else { b"abcdeft/.-"[self.below(10) as usize] }).collect()
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return ".".to_string();
    }
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn digest_pair(d: u64, key: &[u8], v: u64) -> u64 {
    let mut d = mix(d, key.len() as u64);
    for &b in key {
        d = mix(d, b as u64);
    }
    mix(d, v)
}

fn error_code(e: &fst::Error) -> u64 {
    match e {
        fst::Error::Fst(fst::raw::Error::Version { .. }) => 1,
        fst::Error::Fst(fst::raw::Error::Format { .. }) => 2,
        fst::Error::Fst(fst::raw::Error::DuplicateKey { .. }) => 1,
        fst::Error::Fst(fst::raw::Error::OutOfOrder { .. }) => 2,
        _ => 3,
    }
}

/// The ranges asked of each map: no bound, or a bound at a key, near one, or random.
fn ranges(out: &mut Vec<String>, map: &Map<Vec<u8>>, keys: &[Vec<u8>], r: &mut Random) {
    let bound = |r: &mut Random| -> Vec<u8> {
        if !keys.is_empty() && r.below(2) == 0 {
            let mut k = keys[r.below(keys.len() as u64) as usize].clone();
            match r.below(3) {
                0 => {}
                1 => k.push(r.below(256) as u8),
                _ => {
                    k.pop();
                }
            }
            k
        } else {
            r.key(6, false)
        }
    };
    for _ in 0..12 {
        let lo = bound(r);
        let hi = bound(r);
        let lk = r.below(3);
        let hk = r.below(3);
        let mut b = map.range();
        b = match lk {
            1 => b.ge(&lo),
            2 => b.gt(&lo),
            _ => b,
        };
        b = match hk {
            1 => b.le(&hi),
            2 => b.lt(&hi),
            _ => b,
        };
        let mut s = b.into_stream();
        let mut count = 0u64;
        let mut d = 0u64;
        while let Some((k, v)) = s.next() {
            count += 1;
            d = digest_pair(d, k, v);
        }
        out.push(format!("r {} {} {} {} {} {}", hex(&lo), lk, hex(&hi), hk, count, d));
    }
}

/// A map of the pairs, with questions about it.
fn map_case(out: &mut Vec<String>, pairs: &[(Vec<u8>, u64)], absent: &[Vec<u8>], r: &mut Random) -> Vec<u8> {
    out.push(format!("m {}", pairs.len()));
    let mut b = MapBuilder::memory();
    for (k, v) in pairs {
        out.push(format!("k {} {}", hex(k), v));
        b.insert(k, *v).expect("sorted keys");
    }
    let bytes = b.into_inner().expect("memory");
    out.push(format!("b {}", hex(&bytes)));
    let map = Map::new(bytes.clone()).expect("own bytes");
    for (k, _) in pairs.iter().take(3000) {
        let v = map.get(k).map(|v| v.to_string()).unwrap_or("-".to_string());
        out.push(format!("g {} {}", hex(k), v));
    }
    for k in absent {
        let v = map.get(k).map(|v| v.to_string()).unwrap_or("-".to_string());
        out.push(format!("g {} {}", hex(k), v));
    }
    let mut s = map.stream();
    let mut count = 0u64;
    let mut d = 0u64;
    while let Some((k, v)) = s.next() {
        count += 1;
        d = digest_pair(d, k, v);
    }
    out.push(format!("s {} {}", count, d));
    let keys: Vec<Vec<u8>> = pairs.iter().map(|p| p.0.clone()).collect();
    ranges(out, &map, &keys, r);
    bytes
}

fn set_case(out: &mut Vec<String>, keys: &[Vec<u8>]) {
    out.push(format!("x {}", keys.len()));
    let mut b = SetBuilder::memory();
    for k in keys {
        out.push(format!("k {} 0", hex(k)));
        b.insert(k).expect("sorted keys");
    }
    let bytes = b.into_inner().expect("memory");
    out.push(format!("b {}", hex(&bytes)));
}

fn error_case(out: &mut Vec<String>, r: &mut Random) {
    let n = 1 + r.below(30);
    out.push(format!("e {}", n));
    let mut b = MapBuilder::memory();
    let mut last: Vec<u8> = Vec::new();
    for _ in 0..n {
        let k = match r.below(4) {
            0 => last.clone(),
            1 => {
                let mut k = last.clone();
                k.push(b"abc"[r.below(3) as usize]);
                k
            }
            _ => r.key(4, false),
        };
        let v = r.value();
        let code = match b.insert(&k, v) {
            Ok(()) => {
                last = k.clone();
                0
            }
            Err(e) => error_code(&e),
        };
        out.push(format!("i {} {} {}", hex(&k), v, code));
    }
    let bytes = b.into_inner().expect("memory");
    out.push(format!("b {}", hex(&bytes)));
}

/// A damaged copy of good bytes, whether the crate opens it, and keys to look up in it.
fn damaged_case(out: &mut Vec<String>, good: &[u8], keys: &[Vec<u8>], r: &mut Random) {
    let mut bad = good.to_vec();
    match r.below(5) {
        0 => {
            for _ in 0..1 + r.below(4) {
                let i = r.below(bad.len() as u64) as usize;
                bad[i] ^= 1 << r.below(8);
            }
        }
        1 => {
            let i = r.below(bad.len().saturating_sub(24).max(1) as u64) as usize;
            bad[i] = r.below(256) as u8;
        }
        2 => {
            let n = r.below(bad.len() as u64 + 1) as usize;
            bad.truncate(n);
        }
        3 => {
            // Another root address, anywhere in the buffer.
            if bad.len() >= 36 {
                let at = bad.len() - 12;
                let root = r.below(bad.len() as u64 + 40);
                bad[at..at + 8].copy_from_slice(&root.to_le_bytes());
            }
        }
        _ => {
            for b in bad.iter_mut().skip(16) {
                if r.below(8) == 0 {
                    *b = r.below(256) as u8;
                }
            }
        }
    }
    out.push(format!("d {}", hex(&bad)));
    // The crate also opens versions 1 and 2, without a checksum; this port opens only version 3.
    if bad.len() >= 8 {
        let mut v = [0u8; 8];
        v.copy_from_slice(&bad[..8]);
        let version = u64::from_le_bytes(v);
        if bad.len() >= 36 && (version == 1 || version == 2) {
            out.push("n 8".to_string());
            return;
        }
    }
    let code = match Map::new(bad.clone()) {
        Ok(_) => 0,
        Err(e) => error_code(&e),
    };
    out.push(format!("n {}", code));
    for k in keys.iter().take(40) {
        out.push(format!("l {}", hex(k)));
    }
}

/// The word lists that come with the crate's source, which cargo fetched.
fn word_list(name: &str) -> Option<Vec<Vec<u8>>> {
    let home = std::env::var("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cargo"));
    let src = home.join("registry").join("src");
    for dir in std::fs::read_dir(&src).ok()? {
        let path = dir.ok()?.path().join("fst-0.4.7").join("data").join(name);
        if let Ok(text) = std::fs::read(&path) {
            let mut words: Vec<Vec<u8>> =
                text.split(|&b| b == b'\n').filter(|w| !w.is_empty()).map(|w| w.to_vec()).collect();
            words.sort();
            words.dedup();
            return Some(words);
        }
    }
    None
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "../vectors/fst.txt".to_string());
    let path = PathBuf::from(path);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("folder for the cases");
    }
    let mut r = Random { state: 20261223 };
    let mut out: Vec<String> = Vec::new();
    let mut goods: Vec<(Vec<u8>, Vec<Vec<u8>>)> = Vec::new();

    for case in 0..400 {
        let wide = case % 4 == 3;
        let n = match case % 5 {
            0 => r.below(4),
            1 => r.below(40),
            2 => r.below(400),
            _ => r.below(2000),
        };
        let mut keys: Vec<Vec<u8>> = (0..n).map(|_| r.key(if case % 3 == 0 { 3 } else { 12 }, wide)).collect();
        keys.sort();
        keys.dedup();
        let pairs: Vec<(Vec<u8>, u64)> = keys.iter().map(|k| (k.clone(), r.value())).collect();
        let absent: Vec<Vec<u8>> = (0..60).map(|_| r.key(12, wide)).collect();
        let bytes = map_case(&mut out, &pairs, &absent, &mut r);
        goods.push((bytes, keys.clone()));
        let mut set_keys: Vec<Vec<u8>> = (0..r.below(200)).map(|_| r.key(5, false)).collect();
        set_keys.sort();
        set_case(&mut out, &set_keys);
        error_case(&mut out, &mut r);
    }

    let mut lists = 0;
    for name in ["words-10000", "wiki-urls-10000", "words-100000"] {
        if let Some(words) = word_list(name) {
            lists += 1;
            let pairs: Vec<(Vec<u8>, u64)> =
                words.iter().enumerate().map(|(i, w)| (w.clone(), (i as u64).wrapping_mul(2654435761))).collect();
            let absent: Vec<Vec<u8>> = words
                .iter()
                .take(2000)
                .map(|w| {
                    let mut x = w.clone();
                    x.push(b'~');
                    x
                })
                .collect();
            if name == "words-100000" {
                // The benchmark reads this list.
                let mut list = Vec::new();
                for w in &words {
                    list.extend_from_slice(w);
                    list.push(b'\n');
                }
                let at = path.with_file_name("words.txt");
                std::fs::write(&at, list).expect("word list for the benchmark");
            }
            let bytes = map_case(&mut out, &pairs, &absent, &mut r);
            if name != "words-100000" {
                goods.push((bytes, words.iter().take(200).cloned().collect()));
            }
            set_case(&mut out, &words);
        }
    }

    for i in 0..3000 {
        let (good, keys) = &goods[i % goods.len()];
        damaged_case(&mut out, good, keys, &mut r);
    }

    let mut file = std::fs::File::create(&path).expect("file for the cases");
    for line in &out {
        writeln!(file, "{}", line).expect("write");
    }
    println!("wrote {} lines to {}, with {} word lists", out.len(), path.display(), lists);
}
