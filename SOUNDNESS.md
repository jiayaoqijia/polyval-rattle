# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The product is the one of RFC 8452.** `FieldElement::mul` is `dot a b = reduce (clmul (clmul a b) XINV)`: a × b ×
x⁻¹²⁸ modulo P = x¹²⁸ + x¹²⁷ + x¹²⁶ + x¹²¹ + 1, with `clmul` and `reduce` the RFC's long multiplication and division.
The steps are stated in [`polyval/specs/Software.antt`](polyval/specs/Software.antt), operation by operation, and
[`polyval/proofs`](polyval/proofs) proves what they come to:

- `bmul64` gives the low 64 bits of the carry-less product of two words (`bmul-is` in `Field.antt`), by a count of the
  terms that each bit of an integer product collects, and the reversed words give the high half (`full64`). These two
  are the proofs of [leanVM-rattle](https://github.com/jiayaoqijia/leanVM-rattle/tree/62a60f99a06b962709835718293e734a99d0f3fb),
  copied with their notice.
- Karatsuba's four words are the 256-bit carry-less product (`kar-is`).
- The two folds of `mont_reduce` are x⁻¹²⁸ modulo P of that product (`mont-is` in `Reduce.antt`): both sides are
  linear over exclusive or, and the checker computes that they agree on each of the 256 bits.
- So `product a b ≡ dot a b` for every a and b below 2¹²⁸ (`product-is`).

`mulx` is `reduce (v × 2)`: x times v, modulo P, the definition of RFC 8452.

**The hashes add the blocks one after the other.** After `update`, the sum is `absorb dot H S blocks`: for each
block in turn, the sum plus the block, times H. `update_padded` hashes the whole blocks of its bytes and then the rest
with zeros after it, if there is a rest. `finalize` gives the 16 bytes of the sum, `finalize_reset` and `reset` start
again from 0 with the same key, and `verify` is `Ok` exactly when the tag is the one expected. With `absorb-append`, a
message hashed in any pieces has the tag of the whole.

**GHASH is POLYVAL backwards, and its tag is SP 800-38D's.** `GHash::new` keeps H read with its most significant byte
first, times x, and each block is read the same way. Its tag is the sum written with the most significant byte first.
In [`ghash/lemmas`](ghash/lemmas):

- `times-is-dot`: the product of SP 800-38D, `times a h`, is `dot a (mulx h)` for a and h below 2¹²⁸. Both sides are
  linear in a, so it is enough to show it for the powers of x. There `times` is `next`, x for GHASH, taken some number
  of times, and the checker computes that `next` halves what the reduction gives, and three other facts of that kind.
  The laws of `times` are openssl-rattle's.
- `tag-is`: from `GHash::new` with the 16 bytes H, the tag after `update_padded` of the bytes X is `ghash H (pad X)` of
  SP 800-38D. The example's `ghash_of` cites it.
- `appendix-a`: `polyval H X` is ByteReverse(GHASH(mulX_GHASH(ByteReverse(H)), ByteReverse(X₁), …, ByteReverse(Xₙ))),
  as Appendix A of RFC 8452 says, with the definitions of aes-gcm-siv-rattle.

**They never panic**, and they always end.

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
| Does the time depend on the key or the data? | By reading the code, no: it branches only on lengths, and reads memory only at places that the lengths give. That is neither proved nor measured, and the compiler could change it |
| Is the key cleared from memory? | No. There is no `zeroize` |
| Are the hashes hard to forge? | That is the security of the constructions, which is not proved here |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions** in [`polyval/specs`](polyval/specs) and [`ghash/specs`](ghash/specs).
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
