---
name: fst-rattle
description: "Use fst-rattle, a proved port of the Rust crate `fst` for Rattle: an ordered set or map of byte strings to u64 in one compact buffer. Use when Rattle code (.rt files) needs a sorted dictionary of keys that is built once and looked up without unpacking, when it reads such a buffer from a file that someone else wrote, or when porting Rust code that uses `fst`."
license: GPL-3.0-only
---

# fst-rattle

A map from byte strings to `u64`, or a set of byte strings, built from sorted keys into one buffer in the crate's
format, version 3. Lookups and streams read the buffer where it is. Reading any bytes ends with an error or an answer,
and that is proved.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `fst-rattle`. If there is none, clone `https://github.com/jiayaoqijia/fst-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "fst_rattle")
   local_path_override(module_name = "fst_rattle", path = "../fst-rattle")
   ```

3. Add `"@fst_rattle//fst"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use fst::{Map, MapBuilder, Set, SetBuilder};

let mut b = MapBuilder::new();
b.insert(b"bar", 1).unwrap();                     // keys in order
b.insert(b"foo", 2).unwrap();
assert!(b.insert(b"baz", 3).is_err());            // OutOfOrder, and nothing changed
let map = Map::new(b.into_inner()).unwrap();      // into_inner can't fail
assert!(map.get(b"foo") == Some(2) && map.len() == 2);

let mut s = map.range().gt(b"bar").le(b"zzz");    // also ge, lt; map.stream() for all
while let Some((key, value)) = s.next(&map) {     // next takes the map
    // keys come in strictly increasing order
}
```

- **Keys must come sorted.** `MapBuilder::insert` gives `Error::DuplicateKey(key)` for the last key again and
  `Error::OutOfOrder(last, key)` for a smaller one. `SetBuilder::insert` takes a repeat and ignores it.
- **`Map::new` takes a `Vec<u8>`** and gives `Error::Format(len)` or `Error::Version(3, got)`. Versions 1 and 2 are
  refused. The checksum is not checked, so a damaged buffer that opens can give a wrong answer, but never a panic.
- **A stream holds no borrow.** Pass the map to each `next`. Each key costs a walk from the root, 3 to 6 times what the
  crate's stream costs.
- Values add up along a key modulo 2^64, as in the crate.
- There are no automata (Levenshtein, regex, prefix search), no union or intersection of streams, and no reverse
  streams. The README lists what is missing.

## Prove with it

`Rattle.fst.specs` has the definitions. A proof sees a `Map` or a `Set` as an `Fst` with the fields `bytes`, `root` and
`count`, a stream as a `Cursor` with `lo`, `lo_incl`, `hi`, `has_hi`, `hi_incl` and `done`, and a builder as a
`Builder`.

| Word | Meaning |
|:--|:--|
| `opened bs` | What `Map::new` gives: `Ok` of an `Fst`, or the error |
| `decode bs a` | The node whose last byte is at `a`, if its bytes make one: `final`, `final_out`, `ntrans`, … |
| `get bs root key` | What a lookup gives: `walk` from the root along the key |
| `insert st key v`, `add st key`, `finish st` | The builder's steps, as `Result`s, and the bytes it writes |
| `before a b` | Whether `a` comes before `b`, byte by byte |
| `next m c` | The pair a stream gives, and the cursor after it |

| After | The fact is (a step is named after the call and what it binds, as `known.next-a`) |
|:--|:--|
| `Map::new(bytes)` | `known.new.ensures.value : result ≡ opened bytes` |
| `map.get(&key)` | `known.get.ensures.value : result ≡ get self.now.bytes self.now.root key.now` |
| `s.next(&map)` | `known.next.ensures.value : (result, self.new) ≡ next map.now self.old` |
| `b.insert(&key, v)` | `(result, self.new) ≡ step self.old (insert self.old key.now v)` |

The lemmas for callers are under `Rattle.fst.specs.Lemmas`:

| Lemma | Says |
|:--|:--|
| `Opening.opens_version_3 bs f e` | If `opened bs ≡ Ok f`: version 3, at least 36 bytes, and `f.bytes ≡ bs` |
| `Opening.other_versions_refused bs long other` | Another version gives `Err (Version 3 v)` |
| `Order.next_gives m c r c2 e` | A pair that `next` gives is within the bounds, and the cursor then excludes its key |
| `Order.increasing m c r c2 r2 c3 e1 e2` | Of two pairs one after the other, `before r.0 r2.0 ≡ true` |
| `Sharing.compile_shares st fin fo ts other kept` | When `compile` writes no bytes, its address reads as the node asked for (`Reads`) |
| `Joined.map-get ps b e P small m o k bk` | If `fill new_builder ps ≡ Ok b` and `opened (finish b) ≡ Ok m`, then `get m.bytes m.root k ≡ lookup ps k` |
| `Next.map-next ps b e P small m o c bl` | For the same map and a cursor `c` whose `lo` is bytes, `NextOut m (lookup ps) c`: a pair that `next` gives went in, its key is the smallest after `c` below the bound, and the cursor then stands after it; when `c.done ≡ false` and `next` gives `none`, no key that went in is after `c` and below the bound |
| `Keys.lookup-snoc ps k v key` | `lookup (ps ++ [(k, v)]) key` is `some v` if `key` is `k`, else `lookup ps key` |

`fill st ps` is the builder after inserting the pairs `ps` in turn, if each gave `Ok`. `Pairs ps` asks that each key is
bytes and each value is below 2⁶⁴; a slice of `u8` gives the first through `known.ranges.KEY-items`, and `u64` the second.
`small` is `length (finish b) < 2 ^ 64`, from the facts of the `Vec` that `into_inner` gives.

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) proves with `increasing` that the first two keys of a map
come in order, and with `map-get` that a map of one key gives its value. Copy it.

`Next.next-ok` says the same for any map whose `get` answers as a given function, if its root is a `Top` node.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about a quarter of an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
