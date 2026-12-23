<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fst-rattle</h1>

<p align="center">
  <strong>Ordered maps of byte strings in one compact buffer, read with proofs</strong>
  <br />
  The Rust crate <a href="https://github.com/BurntSushi/fst"><code>fst</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20fst%200.4.7-590%2C341%20answers-blue" alt="tested against fst 0.4.7: 590,341 answers" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BurntSushi/fst"><img src="https://img.shields.io/badge/port%20of-fst-dea584?logo=rust&amp;logoColor=white" alt="port of: fst" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** what each function does, stated over the bytes. `get` walks the nodes as the definition of a node's
> bytes reads them; the builder writes exactly the bytes of the crate's format, version 3 with its checksum; `insert`
> gives `DuplicateKey` or `OutOfOrder` exactly when the crate does, and then changes nothing; `Map::new` opens a buffer
> exactly when its length, version and root allow it. A node that the registry shares reads back as exactly the node
> that was asked for. Every function ends and never panics, on any bytes. A stream gives its keys in strictly
> increasing order and within its bounds. And the theorem that joins the two sides: a map that a builder finished
> gives, for each key that went in, its value, and nothing for any other key; and its stream gives every pair that
> went in, in order, and no other. The tests also compare 1,206 buffers with the crate's, byte for byte, and 590,341
> answers.
> **Missing:** automata (Levenshtein, regular expressions, prefixes), the set operations of several streams (union,
> intersection, difference), streams in reverse, writing to an `io::Write`, the versions 1 and 2 of the format, and
> checking the checksum. **Differs:** a stream finds each key from the root instead of keeping a stack, so it holds no
> borrow of the map, and each call of `next` takes it.

A finite state transducer stores a sorted set of byte strings, or a map from them to `u64`, in one buffer. Keys that
start alike share their first nodes, and keys that end alike share their last ones, so a list of words takes about as
much room as the words, or less. A lookup reads the bytes where they are, without unpacking them, so a map can live in
a file that is mapped into memory. Search engines use the Rust crate for their dictionaries of terms. In this port the reader
checks every offset that a buffer gives, so bytes from anywhere give an error or an answer and never a panic or an
endless loop, and the builder is proved to write exactly the bytes of the crate.

```rust
use fst::{Map, MapBuilder};

// Keys go in in order, each with its value.
let mut b = MapBuilder::new();
let words: [&[u8]; 6] = [b"bar", b"bark", b"barn", b"foo", b"food", b"fool"];
let mut i: u64 = 0;
for w in words {
    b.insert(w, i * 10).unwrap();
    i += 1;
}
assert!(b.insert(b"baz", 1).is_err());     // out of order, and the builder stays as it was
let bytes = b.into_inner();                 // 66 bytes, the same as the crate's

// Lookups read the bytes without unpacking them.
let map = Map::new(bytes).unwrap();
assert!(map.get(b"barn") == Some(20));
assert!(map.get(b"ba").is_none());

// A range, in order. The stream takes the map at each step.
let mut s = map.range().ge(b"bark").lt(b"food");
while let Some((k, v)) = s.next(&map) {
    println!("{} -> {}", String::from_utf8_lossy(&k), v);   // bark, barn, foo
}
```

| Claim | Basis |
|:--|:--|
| `get` gives what walking the nodes from the root gives, as the definition of a node's bytes reads them | **Proved**, for every buffer and key |
| The builder writes the crate's bytes: the same nodes, the same sharing of suffixes, and the same footer and checksum | **Proved** against a definition that follows the crate step by step, and **tested** byte for byte in 1,206 buffers |
| Sharing a suffix doesn't change the meaning: a shared address reads as the node that was asked for | **Proved** |
| `insert` refuses an equal or a smaller key, as the crate does, and the builder stays as it was | **Proved** |
| Reading any bytes ends with an error or an answer, never a panic | **Proved** |
| A stream gives its keys in strictly increasing order, within its bounds | **Proved** |
| `get` of the bytes that a builder wrote gives the inserted value, and none for other keys | **Proved**, for every list of pairs that the builder takes |
| A stream of a finished map gives every pair in its bounds, and no other | **Proved**, and **tested** in 590,341 answers |
| Building and lookups take about as long as in the crate, and a stream 3 to 6 times as long | **Measured**, in five runs on one shared machine |

## Features

- **The crate's format**, version 3: buffers written here open in the crate, and the other way round.
- **Suffixes are shared** with the crate's registry, which only shares a node after reading it back from the bytes, so
  sharing can't change what the buffer means. That is proved.
- **Any bytes are safe to read.** Each offset, size and address is checked, and a walk only goes to nodes written
  before the current one, so it ends.
- **Ranges** with `ge`, `gt`, `le` and `lt`, as in the crate.
- **Sets** as well as maps, with the crate's names and errors.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests and the benchmark:

```bash
git clone https://github.com/jiayaoqijia/fst-rattle.git
cd fst-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/fst.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/fst.txt

# The benchmark, here and with the Rust crate, on the crate's list of 100,000 words
bazel run //bench -- $PWD/tests/vectors/words.txt
(cd bench/rust && cargo run --release -- ../../tests/vectors/words.txt)
```

The first build also checks the proofs of Rattle's standard library, which took about a quarter of an hour on 8 cores.
This library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "fst_rattle")
local_path_override(module_name = "fst_rattle", path = "../fst-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@fst_rattle//fst",
    ],
)
```

## Formal verification

Rattle checks a proof for each program that it builds. Each public function has a contract in
[`fst/src/lib.rt`](fst/src/lib.rt), and the contracts name the definitions in [`fst/specs`](fst/specs):

| Definition | What it says |
|:--|:--|
| [`Format.antt`](fst/specs/Format.antt) | What a node's bytes stand for: whether it is final, its final output, and each transition's input, output and target |
| [`Reading.antt`](fst/specs/Reading.antt) | Which buffers open, and what a lookup gives: the walk from the root along the key, adding outputs modulo 2⁶⁴ |
| [`Building.antt`](fst/specs/Building.antt) | Which bytes the builder writes, step by step as the crate does, and when `insert` gives an error |
| [`Streams.antt`](fst/specs/Streams.antt) | Which pair a stream gives next |

### What is proved

**`get` reads the nodes as the definition says.** `get(key)` is `walk` of [`Reading.antt`](fst/specs/Reading.antt):
from the root, it takes the transition for each byte of the key, adds its output, and at the end gives the final
output of the node if it is final. A node is what `decode` of [`Format.antt`](fst/specs/Format.antt) makes of its bytes.
`contains_key` is whether `get` gives a value, and `len` is the count in the footer.

**The builder writes the crate's bytes.** `insert` and `into_inner` give exactly what `insert` and `finish` of
[`Building.antt`](fst/specs/Building.antt) say: the same frames of unfinished nodes, the same nodes written when a
prefix is done, the same sharing of suffixes by the registry of 10,000 rows, and the same footer with the CRC-32C of
the rest. The definition follows the crate's `build.rs` step by step, and the tests check that it gives the same bytes.

**Errors come when the crate's do, and change nothing.** `MapBuilder::insert` gives `DuplicateKey` for the last key
again and `OutOfOrder` for a smaller one, and otherwise `Ok`. After an error the builder is as it was. A
`SetBuilder` takes the last key again and ignores it. `Map::new` gives `Format` for fewer than 36 bytes or an empty
root in a longer buffer, `Version` for any version but 3, and otherwise `Ok`. The lemmas `opens_version_3` and
`other_versions_refused` in [`fst/specs/Lemmas/Opening.antt`](fst/specs/Lemmas/Opening.antt) say this for callers.

**Sharing can't change the meaning.** The registry gives an address of a node written before only after reading
that node back. `compile_shares` in [`fst/specs/Lemmas/Sharing.antt`](fst/specs/Lemmas/Sharing.antt) says what
follows: whenever `compile` writes no bytes, the address it gives decodes to a node with exactly the finality, the
final output, and the input, output and target of each transition that it was given.

**A stream gives its keys in order.** `next` gives what `next` of [`Streams.antt`](fst/specs/Streams.antt) gives: the
smallest key at or after the lower bound, if it is below the upper one, and then the stream stands after that key. The
lemma `increasing` in [`fst/specs/Lemmas/Order.antt`](fst/specs/Lemmas/Order.antt) follows: of two keys one after the
other, the second is larger. The [example](example/src/main.rt) proves its own contract with it.

**A finished map gives back what went in.** `map-get` in [`fst/specs/Lemmas/Joined.antt`](fst/specs/Lemmas/Joined.antt)
says it for callers: if a new builder took the pairs `ps` in turn, each `insert` giving `Ok`, and the bytes of
`into_inner` open as a map `m`, then `get` of `m` gives, for each key, the value of the pair with that key, and `None`
for any key that didn't go in. The proof follows what the builder holds after each key: the nodes it wrote and the
frames of the nodes it hasn't written yet stand together for the pairs so far, and writing a node, freezing a frame or
sharing a suffix keeps that. The [example](example/src/main.rt) proves its own contract with `map-get`.

**A stream gives every pair.** `map-next` in [`fst/specs/Lemmas/Next.antt`](fst/specs/Lemmas/Next.antt) says it for
the same map: each step gives a pair that went in, the smallest key after the stream's place that is below its upper
bound, and the stream then stands after that key; a stream that was not over ends only when no key that went in is left
after its place and below the bound. So a stream of the whole map gives every pair once, in order. The proof follows
`seek` down along the bound and back up, and shows that the smallest inputs from a node lead to its smallest key.

**Any bytes are safe.** Every function is total: it ends, and never panics or reads out of bounds, on every buffer
and key. The reader checks each size and address before it reads, and a walk down only goes to the empty node or to an
address below the current node's, so it can't go round in a circle.

### What is not proved

| Question | What there is instead |
|:--|:--|
| Is the definition of the builder the crate's? | It follows the crate's code, and the tests compare the bytes |
| Is a buffer that opens undamaged? | The checksum is written but not checked. A damaged buffer gives an error or some answer |
| Is it fast? | [Benchmarks](#benchmarks), and nothing is proved |

[SOUNDNESS.md](SOUNDNESS.md) says what the proofs rest on.

## What it took

Lines, without comments and blank ones:

| Code | Contracts | Specification | Proofs |
|--:|--:|--:|--:|
| 1,079 | 165 | 512 | 6,425 |

The builder was the most work. Its state is kept flat, as a list of frames and one list of transitions, so that the
definition can follow the code line by line, and the registry stores only addresses: it compares a node with a row by
decoding the row's bytes again, so a wrong row can only cost room, never meaning.

Most of the proofs are the theorem that a finished map gives back what went in. It follows the builder key by key with
one invariant: a lookup through the frames, down to the nodes already written, gives the lookup of the pairs so far.
Each step of the builder needed its own lemma, since freezing a frame, writing it as a node, sharing a suffix and
moving outputs toward the leaves each change the frames in another way. The stream's theorem then needed that every
node the builder writes is live: it reads back, it is final or has a transition, and its transitions lead to live
nodes. From there, the smallest inputs lead to the smallest key, and `seek` finds the smallest key after its bound.

## Design

**The format.** A buffer starts with a version and a type, then holds the nodes, each written after the nodes it points
to, and ends with the number of keys, the address of the root and a checksum. A node's address is that of its last
byte, where the kind of node is:

```mermaid
flowchart LR
    s["<b>last byte</b>"] --> a{"top bits"}
    a -- "11" --> n["one transition<br/>to the node just before"]
    a -- "10" --> o["one transition<br/>with its target and output"]
    a -- "0x" --> m["any number of transitions,<br/>with sizes, inputs, targets, outputs<br/>and an index if more than 32"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class n,o,m step
```

**Building.** Keys come in order. The builder keeps one unfinished node for each byte of the last key. A new key
shares a prefix with the last one: the nodes after that prefix are finished, written, and looked up in the registry,
which gives the address of an equal node written before if there is one. Outputs are pushed as far towards the root as
the shared prefix allows.

**Streams.** The crate's stream keeps a stack of nodes and a borrow of the map. Here a stream keeps only its bounds and
the last key, and `next` finds the smallest key after it: down along that key as far as the transitions go, back up to
the deepest node with a larger input, and then down along the smallest inputs to a final node. That costs a walk from
the root for each key, but it needs no borrow and ends on any bytes.

## API

| Rust crate | Here |
|:--|:--|
| `MapBuilder::memory()`, `insert(key, value)`, `into_inner()` | `MapBuilder::new()`, `insert(&key, value)`, `into_inner()`, which can't fail |
| `SetBuilder::memory()`, `insert(key)` | `SetBuilder::new()`, `insert(&key)` |
| `Map::new(bytes)`, `get`, `contains_key`, `len` | The same, on a `Vec<u8>` |
| `Set::new(bytes)`, `contains`, `len` | The same |
| `map.stream()`, `map.range().ge(k).lt(k)` | The same, but `next` takes the map: `s.next(&map)` |
| `fst::Error::Fst(raw::Error::…)` | `fst::Error::Version`, `Format`, `DuplicateKey`, `OutOfOrder` |

### What is missing

- Automata: `Levenshtein`, `Regex`, `Str::starts_with` and `Subsequence`, and `search` on a map.
- The set operations of several streams: `OpBuilder` with union, intersection, difference and symmetric difference.
- `into_stream` in reverse, `get_key` by value, `Map::from_iter`, writing to an `io::Write`, and the type in the header.
- The versions 1 and 2 of the format, which `Map::new` refuses with `Version`, and `verify` of the checksum.

## Use it with an AI model

[`skills/fst-rattle`](skills/fst-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/fst-rattle
/plugin install fst-rattle@fst-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/fst-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Build an index of these words to their line numbers, and prove that the lookup never panics on a file that someone
> else wrote.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`fst/src`](fst/src) | The code, with its contracts |
| [`fst/specs`](fst/specs) | The definition, and [lemmas](fst/specs/Lemmas) for callers |
| [`fst/proofs`](fst/proofs) | The proofs |
| [`crc32c`](crc32c) | CRC-32C, with its proofs, from [snap-rattle](https://github.com/jiayaoqijia/snap-rattle) |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

`tests/oracle` builds maps and sets with the crate, version 0.4.7, and writes what it gets; `tests/vector_test`
builds the same here and compares:

| Cases | What is compared |
|:--|:--|
| 400 random maps, from 0 to 2,000 keys, of small alphabets and of all bytes, and values of every size | The bytes, byte for byte; `get` of each key and of 60 others; the whole stream; 12 ranges with every kind of bound |
| 400 random sets, with keys repeated | The bytes |
| 400 builders given keys in any order | Each answer of `insert`, and then the bytes |
| The crate's word lists: 10,000 and 100,000 words, and 10,000 URLs | The same as a random map, and as a set |
| 3,000 damaged buffers: flipped bits, a changed byte, a cut end, another root, or noise | What `Map::new` gives; in those that open, the whole stream and `get` of up to 40 keys must end with an answer |

The result:

```
590341 answers agree, 0 differ; 1206 buffers the same byte for byte; 78898 lookups in damaged buffers answered
```

A buffer of version 1 or 2 gives `Version` here.

## Benchmarks

On one x86-64 machine that was shared with other work, with the crate's list of 100,000 words, each word mapped to its
number. Both sides write the same 1,073,892 bytes. The best of five runs, each the best of 7 rounds:

| For each key | Here | Rust crate |
|:--|--:|--:|
| Building | 572 ns | 860 ns |
| `get` | 266 ns | 301 ns |
| A stream of all pairs | 803 ns | 241 ns |

Single runs gave figures up to twice as high, on both sides, as the load changed: compare on your own machine. The
quickstart runs both. A stream is slower here because it finds each key from the root; the crate keeps a stack.

## FAQ

### Can the crate read the bytes written here, and the other way round?

Yes. The format is the crate's version 3, and the tests compare the bytes. This port doesn't open versions 1 and 2.

### What happens with a buffer from someone else?

`Map::new` checks the header and footer, and each lookup checks every node that it reads. You get an error or an
answer, and it is proved that the program never panics or loops. The checksum is not checked, so a damaged buffer can
give a wrong answer.

### Is it ready for production?

No. See the warning at the top.

### Why does `next` take the map?

So that a stream holds no borrow, which Rattle's proofs handle more simply. It costs a walk from the root for each key.

### Do I have to read the proofs?

No. The contracts in [`fst/src/lib.rt`](fst/src/lib.rt) and the lemmas in [`fst/specs/Lemmas`](fst/specs/Lemmas) are
what a caller needs.

### What happens if I change the code?

`bazel build //...` checks the proofs again, and fails if a contract no longer holds.

### Why is there no CI badge?

Checking the proofs needs a large machine, so they are checked by hand before each commit.

## Security

This is research code, and nobody has audited it. [SECURITY.md](SECURITY.md) says how to report a bug.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). This is a port of [`fst`](https://github.com/BurntSushi/fst) by Andrew Gallant,
under the MIT license or the Unlicense. [THIRD_PARTY.md](THIRD_PARTY.md) lists what comes from elsewhere.
