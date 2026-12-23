# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `fst`

Copyright 2015 Andrew Gallant, under the [MIT](licenses/fst/LICENSE-MIT) license or the
[Unlicense](licenses/fst/UNLICENSE), as its [COPYING](licenses/fst/COPYING) file says.

| Files | Follow |
|:--|:--|
| `fst/src/node.rt` | `src/raw/node.rs` of version 0.4.7: how a node's bytes are laid out and read |
| `fst/src/build.rt` | `src/raw/build.rs`, `src/raw/registry.rs` and `src/raw/node.rs`: the order of the builder's steps, which bytes it writes, and the table of common inputs |
| `fst/src/lib.rt` | `src/raw/mod.rs`, `src/map.rs` and `src/set.rs`: the header and footer, the checks of `new`, and the errors |
| `fst/specs/Format.antt` | `src/raw/node.rs`: what a node's bytes stand for |

The streams in `fst/src/stream.rt` find each key in their own way, and follow the crate only in what they give.
`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it, with the word lists of its `data` folder
that the tests and the benchmark read. No copy of it is in this repository.

## snap-rattle

The package `crc32c`, with its proofs, is copied from [snap-rattle](https://github.com/jiayaoqijia/snap-rattle), which
is by the same author and under the same license. Its files keep their notice. snap-rattle adapted part of it from
[crc32fast-rattle](https://github.com/jiayaoqijia/crc32fast-rattle).

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
