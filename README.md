<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">polyval-rattle</h1>

<p align="center">
  <strong>The universal hashes of AES-GCM-SIV and AES-GCM, with proofs</strong>
  <br />
  The Rust crates <a href="https://github.com/RustCrypto/universal-hashes"><code>polyval</code> and <code>ghash</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20polyval%200.7.3%20and%20ghash%200.6.0-345%2C590%20cases-blue" alt="tested against polyval 0.7.3 and ghash 0.6.0: 345,590 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/universal-hashes"><img src="https://img.shields.io/badge/port%20of-polyval%20%26%20ghash-dea584?logo=rust&amp;logoColor=white" alt="port of: polyval and ghash" /></a>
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
> **Proved:** POLYVAL is the one of RFC 8452. `mul` is dot(a, b) = a × b × x⁻¹²⁸ modulo the polynomial of RFC 8452,
> and `update`, `update_padded` and `finalize` hash the blocks one after the other with dot, so that hashing a message
> in any pieces gives the tag of the whole. Each step is proved: `bmul64` with its masks is the low half of a carry-less
> product, the high half comes from the reversed words, Karatsuba's four words are the 256-bit product, and the two
> folds are the Montgomery reduction. `mulx` is x times the element. GHASH's tag after `update_padded` is the one of
> NIST SP 800-38D (`tag-is`), since the standard's product of a and H is dot(a, H × x). Appendix A of RFC 8452,
> POLYVAL by way of the standard's GHASH, is a lemma (`appendix-a`).
> **Only tested:** nothing more; the tests compare 345,590 cases with the Rust crates, and the vector of RFC 8452.
> **Missing:** the crates' hardware backends (CLMUL and PMULL), their `zeroize` feature, and the traits of
> `universal-hash`: here the functions are methods of the types. The [whole list](#what-is-missing) is below.
> **Limits:** nothing here branches on, or looks up a table with, the key or the data, but that is not proved, and
> the time was not measured.

POLYVAL and GHASH are the hashes inside AES-GCM-SIV and AES-GCM: each block is added to a sum, and the sum is
multiplied by the key in a field of 2¹²⁸ elements. RustCrypto's crates `polyval` and `ghash` do this with the
processor's carry-less multiplication when there is one, and else in software, by integer products with holes, so that
no step depends on a secret. This port is the software path, proved to hash block by block, in pieces or whole.

```rust
use ghash::GHash;
use polyval::Polyval;

let h = [0x25u8, 0x62, 0x93, 0x47, 0x58, 0x92, 0x42, 0x76, 0x1d, 0x31, 0xf8, 0x26, 0xba, 0x4b, 0x75, 0x7b];
let x1 = [0x4fu8, 0x4f, 0x95, 0x66, 0x8c, 0x83, 0xdf, 0xb6, 0x40, 0x17, 0x62, 0xbb, 0x2d, 0x01, 0xa2, 0x62];

let mut hash = Polyval::new(&h);
hash.update(&[x1]);                           // whole blocks
hash.update_padded(b"and a rest");            // zeros after the rest, to a whole block
let tag = hash.finalize();

let mut g = GHash::new(&h);
g.update_padded(b"additional data");
let ok = g.verify(&tag).is_ok();              // every byte is compared, whatever the first that differs
```

| Claim | Basis |
|:--|:--|
| `bmul64`, `karatsuba`, `mont_reduce` and `mulx` compute what their definitions in `polyval/specs/Software.antt` say | **Proved**, for every input |
| `mulx` is the element times x, modulo x¹²⁸ + x¹²⁷ + x¹²⁶ + x¹²¹ + 1 | **Proved** |
| The crate's product is RFC 8452's dot(a, b) = a × b × x⁻¹²⁸ modulo P, for every pair of elements | **Proved** |
| The hash of blocks is the sum, block after block, of dot; in pieces it is the hash of the whole | **Proved** |
| `update_padded` adds zeros only after a rest, and `verify` is `Ok` exactly when the tag is the one expected | **Proved** |
| GHASH is POLYVAL of the blocks read the other way round, with the key H times x | **Proved**, for the code as written |
| The tag of GHASH is the one of SP 800-38D, and POLYVAL is Appendix A's GHASH of the reversed blocks | **Proved**, as lemmas that the example cites |
| The tags are those of the Rust crates | **Tested**, 345,590 cases and the RFC's vector |
| No branch and no table lookup depend on a secret | **By reading the code**: not proved |
| A block takes about as long as with the crates' software, and 20 times as long as with CLMUL | **Measured**, on one machine |

## Features

- **The crates' own algorithm**: BearSSL's `bmul64` with masks of every fourth bit, Karatsuba's three products with
  reversed words for the high halves, and the Montgomery reduction of `polyval` 0.7.3. GHASH is POLYVAL of reversed
  blocks, as in `ghash` 0.6.0 and Appendix A of RFC 8452.
- **Hashing in pieces**: `update` takes whole blocks, `update_padded` any bytes, and `finalize_reset` of `Polyval` gives the
  tag and starts again with the same key.
- **A comparison of tags** that reads every byte, whatever the first that differs.
- **Laws to cite** in your own proofs: hashing A and then B is hashing A followed by B.
- **No unsafe code, no axioms, no dependencies** beyond Rattle's standard library.

[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/331dda2) proves another GHASH, bit by bit and with
tables, against SP 800-38D, and [aes-gcm-siv-rattle](https://github.com/jiayaoqijia/aes-gcm-siv-rattle) computes
POLYVAL with that GHASH. This port takes the definition of SP 800-38D from the first, in
[`ghash/specs/Nist.antt`](ghash/specs/Nist.antt), and nothing else. RustSec lists no advisories for `polyval` or
`ghash`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Bazelisk](https://bazel.build/install/bazelisk) installed as `bazel`,
and [rustup](https://rustup.rs). Rattle has no package manager and no binary release, so the block below builds its
compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/polyval-rattle.git
cd polyval-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crates, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/polyval.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/polyval.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 10 cores. This
library's own proofs take a few minutes more. The example prints the vector of RFC 8452, Appendix A, and GHASH of the
same key and blocks:

```
POLYVAL [f7, a3, b4, 7b, 84, 61, 19, fa, e5, b7, 86, 6c, f5, e5, b7, 7e]
same as RFC 8452: true
GHASH [bd, 9b, 39, 97, 04, 67, 31, fb, 96, 25, 1b, 91, f9, c9, 9d, 7a]
```

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "polyval_rattle")
local_path_override(module_name = "polyval_rattle", path = "../polyval-rattle")
```

Then add `"@polyval_rattle//polyval"` or `"@polyval_rattle//ghash"` to the `deps` of your target, beside
`"@rattle//library/std"`. [`example`](example) is a whole program with a contract and its proof, to start from.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
definitions in [`polyval/specs`](polyval/specs) and [`ghash/specs`](ghash/specs). A block is the number whose bytes it
lists, the least significant first, and bit i of that number is the coefficient of xⁱ. This is the core:

```
-- one block: the sum plus the block, times the key, with `times` for the product
step times H S X = times (bit_xor S (of_little_endian X)) H
absorb times H S [] = S
absorb times H S (X ∷ rest) = absorb times H (step times H S X) rest

-- the product of the code: Karatsuba's three products, then the Montgomery reduction
product a b = mont (karatsuba a b)

-- RFC 8452, section 3
dot a b = reduce (clmul (clmul a b) XINV)          -- a × b × x^-128 modulo P
mulx v = reduce (v * 2)                            -- v × x modulo P
polyval H X = little_endian 16 (absorb dot (of_little_endian H) 0 (blocks_of X))
```

The contracts of `Polyval` say `absorb dot`, as the RFC does. `product-is` in
[`polyval/proofs/Reduce.antt`](polyval/proofs/Reduce.antt) proves `product a b ≡ dot a b` for a and b below 2¹²⁸, and
the answers of `mul` and `proc_block` cite it. `clmul` and `reduce` are the RFC's long multiplication and division,
a bit at a time, so the definitions are short to check against it.

```mermaid
flowchart LR
    src["<b>polyval/src, ghash/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>specs</b><br/>the sum of blocks, the product"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Its contract says |
|:--|:--|
| `bmul64`, `karatsuba`, `mont_reduce` | What `bmul`, `karatsuba` and `mont` in `Software.antt` give: the same words, step by step |
| `FieldElement::mul` | `dot`: a × b × x⁻¹²⁸ modulo P |
| `FieldElement::mulx` | x times the element, modulo P, and below 2¹²⁸ |
| `FieldElement::reverse`, `from_bytes`, `to_bytes`, `add` | The bytes in the other order; the number of the bytes; exclusive or |
| `Polyval::new`, `GHash::new` | The key, and a sum of 0. For GHASH the key is H read the other way round, times x |
| `update` | The sum after each block, one after the other, with `dot` |
| `update_padded` | The same, for the whole blocks and then the rest with zeros after it, if there is a rest |
| `finalize`, `finalize_reset`, `reset` | The 16 bytes of the sum; and a sum of 0 again with the same key |
| `verify` | `Ok` exactly when the tag is the one expected |

And laws in [`polyval/specs/Lemmas.antt`](polyval/specs/Lemmas.antt) and [`ghash/specs/Lemmas.antt`](ghash/specs/Lemmas.antt),
which your own proofs can cite:

| Lemma | Says |
|:--|:--|
| `absorb-append` | Hashing A and then B is hashing A followed by B |
| `absorb-same` | Two products that agree give the same sums |
| `xinv-inverse` | XINV times x¹²⁸ is 1, modulo P |
| `times-is-dot` (`Rattle.ghash.specs.Lemmas.Standard`) | The product of SP 800-38D: `times a h ≡ dot a (mulx h)` |
| `tag-is` (`Rattle.ghash.specs.Lemmas.Hash`) | From `GHash::new`, the tag after `update_padded` is `ghash H (pad X)` of SP 800-38D |
| `appendix-a` (`Rattle.ghash.specs.Lemmas.AppendixA`) | `polyval H X` is ByteReverse(GHASH(mulX_GHASH(ByteReverse(H)), ByteReverse(X₁), …)) |

Every function is total in the sense of `#![total]`, and none panics.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Here they are those of RFC 8452, section 3, and of SP 800-38D, section 6.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about time, and nothing about how hard the hashes are to forge. [SOUNDNESS.md](SOUNDNESS.md) has
the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 234 | 200 | 427 |

Most of the proofs are about the bit reversals of Karatsuba's high halves, the last block of `update_padded`, and the
loop of `verify`.

## Design

**Products with holes.** A 64-bit integer product of x and y mixes carries into every bit. `bmul64` splits each into
four parts that keep every fourth bit. In the integer product of two parts, each bit of the result collects at most 15
terms below bit 60, so the count fits in four bits, and its lowest bit is the carry-less one. Four such products with
the right parts, and masks, give the low 64 bits of the carry-less product. The proof of this count, and of the high
halves below, is [leanVM-rattle](https://github.com/jiayaoqijia/leanVM-rattle/tree/62a60f99a06b962709835718293e734a99d0f3fb)'s,
which proves the same `bmul64`.

```mermaid
flowchart LR
    x["block + sum"] --> k["<b>Karatsuba</b><br/>three products of 64 bits"]
    h["key"] --> k
    k -- "high halves from<br/>reversed words" --> w["256-bit product"]
    w --> m["<b>Montgomery</b><br/>× x^-128 mod P"]
    m --> s["new sum"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class k,m step
    class s done
```

**High halves by reversal.** `bmul64` gives only the low half of a product. The high half is the low half of the
product of the two words with their bits reversed, reversed again and shifted by one. The contract of `karatsuba` names
each of the seven reversals. Karatsuba's middle product is the sum of the four, since a carry-less product distributes
over exclusive or.

**The reduction, bit by bit.** The two folds of `mont_reduce` and RFC 8452's x⁻¹²⁸ modulo P are both linear over
exclusive or. So they agree on every product once they agree on each of its 256 bits, and the checker computes those
256 cases.

**GHASH is POLYVAL backwards.** GHASH reads a block with its most significant bit first, POLYVAL with the least. With
the bytes of each block reversed, and the key H reversed and times x, the sums are the same numbers, as Appendix A of
RFC 8452 says. `GHash` holds a `Polyval` and does just that.

**Constant time by construction.** The only branches are on lengths, and the only memory reads are at places that the
lengths give. That is a property of the code that you can read, and not one that Rattle proves.

## API

`polyval` has `Polyval` with `new`, `update`, `update_padded`, `finalize`, `finalize_reset`, `reset` and `verify`, and
`FieldElement` with `from_bytes`, `to_bytes`, `from_u128`, `to_u128`, `reverse`, `add`, `mul` and `mulx`, as the crate's
`hazmat` module has. `ghash` has `GHash` with `new`, `update`, `update_padded`, `finalize` and `verify`. Both hashers have `clone`.

### What is missing

- **The hardware backends.** The crates use CLMUL on x86-64 and PMULL on ARM when the processor has them. Here there is
  only the software one, as with the crate's `polyval_backend = "soft"`.
- **The traits of `universal-hash`**: `KeyInit`, `UniversalHash`, `Reset`, `BlockSizeUser` and the others. Here the
  functions are methods, and keys and blocks are `[u8; 16]`.
- **`zeroize`.** Nothing clears the key when a value is dropped.
- **`Polyval::new_with_init_block`, and `Debug` for the hashers.**

### How it differs

- **`verify` is a method of the hasher** and reads all 16 bytes. The crates have it in the trait `UniversalHash`, with
  `subtle`'s comparison.
- **`GHash` has no `finalize_reset` and no `reset`**, as in the crate. `Polyval`'s keep the key.

## Use it with an AI model

[`skills/polyval-rattle`](skills/polyval-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/polyval-rattle
/plugin install polyval-rattle@polyval-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/polyval-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Hash the additional data and the text of a message with POLYVAL, in two calls, and prove that the tag is the hash of
> both together.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`polyval/src`](polyval/src) | POLYVAL and the field arithmetic, with their contracts |
| [`polyval/specs`](polyval/specs) | RFC 8452's definitions, the crate's arithmetic step by step, and laws for callers |
| [`polyval/proofs`](polyval/proofs) | The proofs |
| [`ghash`](ghash) | GHASH, with the definition of SP 800-38D in `specs/Nist.antt` |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crates |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 345,590 cases, and compares each tag and product with what `polyval` 0.7.3 and `ghash`
0.6.0 gave. Among them are

- every product of two single bits whose places differ by a multiple of 3, and 200,000 products of random, sparse,
  dense, zero and all-ones elements;
- `mulx` of every single bit and of 20,000 elements;
- for each of the two hashes, 20,000 keys, each with up to 40 blocks through `update`, up to 299 bytes through
  `update_padded`, and both in one hash, then the tag, and more data after it: by `finalize_reset` for POLYVAL, and
  by a clone for GHASH.

The example checks the vector of RFC 8452, Appendix A, with `verify`.

To check that the contracts say enough, 29 bugs were planted in the code, one at a time, and the build refused each
of them. In 18 of them it named a goal of a contract that no longer held, or values for which a proof failed: a mask of
`bmul64` with a bit missing, two of its parts swapped, a fold of the reduction by 6 for 7, the element squared in `mul`,
bits reversed for bytes, a key read the other way, key and sum swapped in a block, the first block skipped (in both
hashes), the last whole block skipped by `update_padded` (in both), a tag that is always zero, a sum that
`finalize_reset` keeps, a sum of 1 after `reset`, the last byte not compared by `verify` (in both), and a block and a
tag of GHASH not reversed. In the other 11, among them every bug in `karatsuba` and `mulx`, only a proof by hand no
longer fitted, which says less.

Five more bugs were planted in the code and in its step-by-step definition at once, so that those contracts still
held and only the proof that the product is dot(a, b) could refuse them: a mask of `bmul64` without its lowest bits,
a high half shifted by two, Karatsuba's middle product without z1, and each fold of the reduction by a power off by
one. The build refused all five, at the step of the proof that no longer held: the count of `bmul64`, Karatsuba's
words, and the reduction's folds.

Nine bugs were planted in what the proofs against SP 800-38D and Appendix A cover, one at a time. Five went into the
code, with its contract or its step changed too where that would have caught it first: the example's `ghash_of` hashing
the data twice, `GHash::new` without the key times x, `GHash::proc_block` without reversing the block, `finalize`
without reversing the tag, and `Polyval::proc_block` reading blocks the other way round. Four went into the
definitions that the proofs rest on: R of SP 800-38D with x¹²⁶ for x¹²⁷, `next` shifting by two, `pad` with a block of
zeros too many, and `mulX_GHASH` without x. The build refused all nine, in `tag-is`, `chain-is`, the computed checks of
`times-is-dot`, the laws of `times`, `padded-is` and `appendix-a`.

## Benchmarks

Nanoseconds for each block of 16 bytes, the lower the better. `Rust` is the crates, compiled by rustc 1.97 with LTO,
which pick the processor's carry-less multiplication when it has one. Rattle always assumes a processor with AVX2, and
the next column lets rustc assume it too. The last column is the crates' software, the same algorithm as here, which
`RUSTFLAGS='--cfg polyval_backend="soft"'` selects.

| Hash | This crate | Rust | Rust with AVX2 | Rust, software |
|:--|--:|--:|--:|--:|
| POLYVAL of 16 KiB | 65.8 ns | **3.20 ns** | **3.19 ns** | 68.1 ns |
| POLYVAL of 16 KiB less a byte, padded | 66.2 ns | **3.25 ns** | **3.25 ns** | 65.0 ns |
| GHASH of 16 KiB | 67.3 ns | **5.26 ns** | 5.95 ns | 68.2 ns |
| A new GHASH key, and one block | 71.3 ns | 69.7 ns | **68.1 ns** | 93.6 ns |

These are the best of 75 runs on a shared cloud machine that others were using at the time, so small differences mean
little. The port has only the software path, so the crates with CLMUL are far faster. `bazel run //bench` and `cargo
run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for AES-GCM or AES-GCM-SIV?

Not in production: nobody has audited it. And for a cipher you also need AES and the rest of the construction. Both
[aes-gcm-siv-rattle](https://github.com/jiayaoqijia/aes-gcm-siv-rattle) and
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/331dda2) have whole ciphers, proved against the
standards.

### Are the tags the same as the Rust crates'?

In every test, yes, and for the vector of RFC 8452. POLYVAL's tag is proved to be the RFC's for every input.

### Is GHASH proved against SP 800-38D?

Yes. Read with bit i of a number as the coefficient of xⁱ, a block of GHASH is the same number as the block of
POLYVAL with its bytes reversed. Then the standard's `next`, times x for GHASH, is times x⁻¹ modulo P, and the
standard's product of a and H is dot(a, H × x). `times-is-dot` proves it by linearity: the checker computes the
cases on powers of x. `tag-is` carries it to the tag, and the example's `ghash_of` cites it.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use the crates there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //polyval:polyval.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/polyval-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does, and so
does a branch or a memory access that depends on a secret.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

polyval-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The algorithm follows RustCrypto's [`polyval`](https://github.com/RustCrypto/universal-hashes) and `ghash`, by the
RustCrypto developers, which are under the [MIT](licenses/polyval/LICENSE-MIT) or the
[Apache 2.0](licenses/polyval/LICENSE-APACHE) license. `bmul64` is Thomas Pornin's, from BearSSL. None of them has a
part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
