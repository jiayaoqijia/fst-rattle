// Copyright 2026 The fst-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer: the bytes that the
// builders write, byte for byte, and what lookups, streams, ranges and damaged buffers give. The first lines of
// tests/oracle say how to read it. In a damaged buffer that opens, each lookup and the whole stream must end with an
// answer.

use fst::{Error, Map, MapBuilder, SetBuilder, Stream};

// The field that starts at `from`, and where the next one starts.
fn field(data: &[u8], from: usize) -> (&[u8], usize) {
    let mut i = from;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        i += 1;
    }
    (&data[from..i], i + 1)
}

fn number(f: &[u8]) -> u64 {
    let mut v: u64 = 0;
    for &c in f {
        v = v.wrapping_mul(10).wrapping_add((c - b'0') as u64);
    }
    v
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

fn unhex(f: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if f == b"." {
        return out;
    }
    let mut i = 0;
    while i + 1 < f.len() {
        out.push(digit(f[i]) * 16 + digit(f[i + 1]));
        i += 2;
    }
    out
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

fn drain(mut s: Stream, map: &Map) -> (u64, u64) {
    let mut count = 0;
    let mut d = 0;
    while let Some((k, v)) = s.next(map) {
        count += 1;
        d = digest_pair(d, &k, v);
    }
    (count, d)
}

fn code(e: &Error) -> u64 {
    match e {
        Error::Version(_, _) => 1,
        Error::Format(_) => 2,
        Error::DuplicateKey(_) => 1,
        Error::OutOfOrder(_, _) => 2,
    }
}

fn value(v: Option<u64>) -> Vec<u8> {
    match v {
        None => b"-".to_vec(),
        Some(v) => v.to_string().into_bytes(),
    }
}

enum Building {
    Nothing,
    OfMap(MapBuilder),
    OfSet(SetBuilder),
}

struct Tally {
    passed: u64,
    failed: u64,
    bytes_same: u64,
    damaged_lookups: u64,
}

impl Tally {
    fn check(&mut self, same: bool, line: u64, what: &str) {
        if same {
            self.passed += 1;
        } else {
            self.failed += 1;
            if self.failed <= 20 {
                println!("line {}: {} differs from the crate", line, what);
            }
        }
    }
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
    let mut t = Tally { passed: 0, failed: 0, bytes_same: 0, damaged_lookups: 0 };
    let mut building = Building::Nothing;
    let mut map: Option<Map> = None;
    let mut damaged: Option<Vec<u8>> = None;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let op = data[from];
        let (_, mut at) = field(&data, from);
        let mut fields: Vec<&[u8]> = Vec::new();
        while at <= data.len() && at > 0 && data[at - 1] != b'\n' {
            let (f, next) = field(&data, at);
            fields.push(f);
            at = next;
        }
        from = at;
        match op {
            b'm' | b'e' => {
                building = Building::OfMap(MapBuilder::new());
                map = None;
            }
            b'x' => {
                building = Building::OfSet(SetBuilder::new());
                map = None;
            }
            b'k' => {
                let key = unhex(fields[0]);
                let ok = match &mut building {
                    Building::OfMap(b) => b.insert(&key, number(fields[1])).is_ok(),
                    Building::OfSet(b) => b.insert(&key).is_ok(),
                    Building::Nothing => false,
                };
                t.check(ok, line, "an insert");
            }
            b'i' => {
                let key = unhex(fields[0]);
                let got = match &mut building {
                    Building::OfMap(b) => match b.insert(&key, number(fields[1])) {
                        Ok(()) => 0,
                        Err(e) => code(&e),
                    },
                    _ => 9,
                };
                t.check(got == number(fields[2]), line, "the answer of an insert");
            }
            b'b' => {
                let want = unhex(fields[0]);
                let built = std::mem::replace(&mut building, Building::Nothing);
                let bytes = match built {
                    Building::OfMap(b) => b.into_inner(),
                    Building::OfSet(b) => b.into_inner(),
                    Building::Nothing => Vec::new(),
                };
                let same = bytes == want;
                if same {
                    t.bytes_same += 1;
                }
                t.check(same, line, "the bytes");
                map = Map::new(bytes).ok();
            }
            b'g' => {
                let key = unhex(fields[0]);
                let got = match &map {
                    Some(m) => value(m.get(&key)),
                    None => b"?".to_vec(),
                };
                t.check(got.as_slice() == fields[1], line, "a lookup");
            }
            b'l' => {
                // A key to look up in a damaged buffer: any answer will do, as long as there is one.
                if let Some(m) = &map {
                    let _ = m.get(&unhex(fields[0]));
                    t.damaged_lookups += 1;
                }
            }
            b's' => {
                let got = match &map {
                    Some(m) => drain(m.stream(), m),
                    None => (u64::MAX, 0),
                };
                t.check(got == (number(fields[0]), number(fields[1])), line, "the stream");
            }
            b'r' => {
                let lo = unhex(fields[0]);
                let hi = unhex(fields[2]);
                let got = match &map {
                    Some(m) => {
                        let mut s = m.range();
                        s = match number(fields[1]) {
                            1 => s.ge(&lo),
                            2 => s.gt(&lo),
                            _ => s,
                        };
                        s = match number(fields[3]) {
                            1 => s.le(&hi),
                            2 => s.lt(&hi),
                            _ => s,
                        };
                        drain(s, m)
                    }
                    None => (u64::MAX, 0),
                };
                t.check(got == (number(fields[4]), number(fields[5])), line, "a range");
            }
            b'd' => {
                damaged = Some(unhex(fields[0]));
                map = None;
            }
            b'n' => {
                let bytes = damaged.take().unwrap_or_default();
                let opened = Map::new(bytes);
                let got = match &opened {
                    Ok(_) => 0,
                    Err(e) => code(e),
                };
                let want = number(fields[0]);
                if want == 8 {
                    // Version 1 or 2, which this port refuses.
                    t.check(got == 1, line, "refusing an older version");
                } else {
                    t.check(got == want, line, "opening a damaged buffer");
                }
                map = opened.ok();
                // The whole stream of a damaged buffer must end too.
                if let Some(m) = &map {
                    let _ = drain(m.stream(), m);
                }
            }
            _ => {
                t.check(false, line, "an unknown line");
            }
        }
    }
    println!(
        "{} answers agree, {} differ; {} buffers the same byte for byte; {} lookups in damaged buffers answered",
        t.passed, t.failed, t.bytes_same, t.damaged_lookups
    );
    if t.failed > 0 {
        std::process::exit(1);
    }
}
