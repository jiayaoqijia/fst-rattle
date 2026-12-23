# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

This library reads buffers that may come from anyone. Reading any bytes gives an error or an answer, never a panic, a
read out of bounds or an endless loop, and that is proved. A buffer that opens isn't checked against its checksum, so
damaged bytes may give wrong answers.

## Report a bug

Please report security bugs [privately on
GitHub](https://github.com/jiayaoqijia/fst-rattle/security/advisories/new), and not in a public issue. Say which
commit you used, and give the bytes and the calls that show the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, such as a value that `get` gives for a key that the builder didn't get.
- A panic or an endless loop on any buffer.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report: the proofs say nothing about time, memory use or timing attacks, a damaged
buffer that opens can give wrong answers, and a program can end because it has no stack or heap left.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
