# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**A lookup reads the nodes as the definition says.** `get`, `contains_key` and `contains` give what `walk` of
[`fst/specs/Reading.antt`](fst/specs/Reading.antt) gives, where a node is what `decode` of
[`fst/specs/Format.antt`](fst/specs/Format.antt) makes of its bytes: whether it is final, its final output, and the
input, output and target of each transition. It holds for every buffer that opens and every key.

**The builder writes the bytes that its definition says.** `MapBuilder` and `SetBuilder` give, after each `insert` and
in `into_inner`, exactly the state and the bytes of [`fst/specs/Building.antt`](fst/specs/Building.antt). That
definition follows the crate's builder step by step, with its registry of shared suffixes. `compile_shares` in
[`fst/specs/Lemmas/Sharing.antt`](fst/specs/Lemmas/Sharing.antt) says that a node which the registry shares reads,
at the address it gives, as exactly the node that was asked for.

**Errors come exactly when they should.** `insert` gives `DuplicateKey`, `OutOfOrder` or `Ok` as `insert` and `add`
of the definition say, and after an error the builder is unchanged. `Map::new` and `Set::new` give `Format`, `Version`
or `Ok` as `opened` says. `opens_version_3` and `other_versions_refused` in
[`fst/specs/Lemmas/Opening.antt`](fst/specs/Lemmas/Opening.antt) state it for callers.

**A stream gives keys in order and within its bounds.** `next` gives what `next` of
[`fst/specs/Streams.antt`](fst/specs/Streams.antt) gives. `next_gives` and `increasing` in
[`fst/specs/Lemmas/Order.antt`](fst/specs/Lemmas/Order.antt) follow: each key is within the bounds, and comes after
the key before it.

**Nothing panics, and everything ends**, on any bytes and any key. The library is compiled with `#![total]`.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does `get` of the bytes a builder wrote give exactly the inserted value, and none for other keys? | The builder and the reader are both defined over the bytes, but the theorem that joins them is not proved. The tests check it in 1,206 buffers and 590,341 answers |
| Does a stream give every pair of the map, and no other? | Order and bounds are proved. That no pair is left out or added is tested |
| Is the definition of the builder the crate's? | It follows the crate's code, and the bytes are the same as the crate's in every test |
| Does a damaged buffer give the right answer? | No: the checksum is not checked. It gives an error or some answer |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the format, the builder and the streams**, in `Format.antt`, `Reading.antt`, `Building.antt`
  and `Streams.antt` of [`fst/specs`](fst/specs).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
