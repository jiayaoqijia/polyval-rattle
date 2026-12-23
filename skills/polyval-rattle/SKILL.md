---
name: polyval-rattle
description: "Use polyval-rattle, proved ports of the Rust crates polyval and ghash for Rattle. Use when Rattle code (.rt files) needs POLYVAL (AES-GCM-SIV, RFC 8452) or GHASH (AES-GCM, NIST SP 800-38D), when porting Rust code that uses `polyval` or `ghash`, or when a proof has to say what a tag of several pieces is."
license: GPL-3.0-only
---

# polyval-rattle

POLYVAL and GHASH, the universal hashes of AES-GCM-SIV and AES-GCM, as the Rust crates `polyval` 0.7.3 and `ghash`
0.6.0 compute them in software. The contracts are proved, so your own proofs can build on them. The field product
is proved to be the one of RFC 8452, so POLYVAL's tag is the RFC's, and GHASH's tag is proved to be the one of SP
800-38D (`tag-is` in `Rattle.ghash.specs.Lemmas.Hash`).

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `polyval-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/polyval-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "polyval_rattle")
   local_path_override(module_name = "polyval_rattle", path = "../polyval-rattle")
   ```

3. Add `"@polyval_rattle//polyval"` or `"@polyval_rattle//ghash"` to the `deps` of the target in `BUILD.bazel`,
   beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use ghash::GHash;
use polyval::Polyval;

let mut hash = Polyval::new(&key);          // key: [u8; 16]
hash.update(&blocks);                       // blocks: &[[u8; 16]]
hash.update_padded(&bytes);                 // any bytes; a rest gets zeros after it
let tag = hash.finalize_reset();            // the tag, and a sum of 0 again

let mut g = GHash::new(&key);
g.update_padded(&aad);
let ok = g.verify(&tag).is_ok();
```

- **Keys, blocks and tags are `[u8; 16]`**, and the functions are methods: there are no traits of `universal-hash`.
- **Only the software path**: no CLMUL or PMULL, and no `zeroize`.
- **`GHash` has no `finalize_reset` and no `reset`**, as in the crate. Clone it to take a tag and go on.

## Prove with it

`Rattle.polyval.specs` has the definitions. A proof sees a `Polyval` as a `State` with fields `key` and `sum`, numbers
below 2¹²⁸, and a block as `of_little_endian` of its bytes. A `GHash` is the same `State`, and its blocks are
`of_big_endian`.

| Word | Meaning |
|:--|:--|
| `state h y` | A `State` with key h and sum y |
| `dot a b` | RFC 8452's product, a × b × x⁻¹²⁸ modulo P, which `mul` and `update` use |
| `step times H S X`, `absorb times H S blocks` | One block, and all of them in turn, with `times` for the product |
| `padded X` | The blocks that `update_padded` hashes |
| `polyval H X` | RFC 8452's POLYVAL of the whole blocks of X |
| `mulx v` | v times x, modulo P |

`Rattle.ghash.specs` has `step K S X` and `absorb K S blocks` for GHASH, with K the key times x.

| Lemma | Says |
|:--|:--|
| `absorb-append` (`Rattle.polyval.specs.Lemmas`) | `absorb t H S (A ++ B) ≡ absorb t H (absorb t H S A) B` |
| `absorb-append` (`Rattle.ghash.specs.Lemmas`) | The same, for GHASH |
| `absorb-same` | Two products that agree give the same sums |
| `times-is-dot` (`Rattle.ghash.specs.Lemmas.Standard`) | `times a h ≡ dot a (mulx h)`: SP 800-38D's product is dot with the key times x |
| `tag-is` (`Rattle.ghash.specs.Lemmas.Hash`) | The tag after `GHash::new` and `update_padded` is `ghash H (pad X)` of SP 800-38D |
| `appendix-a` (`Rattle.ghash.specs.Lemmas.AppendixA`) | `polyval H X` is Appendix A's GHASH of the reversed key and blocks |

The example's `in_two` shows two calls of `update` proved to be one over both lists:

```rattle
pub fn in_two(key: &[u8; 16], a: &[[u8; 16]], b: &[[u8; 16]]) -> [u8; 16]
    ensures { result ≡ little_endian 16 (absorb dot (of_little_endian key.now) 0 (a.now ++ b.now)) }
{
    let mut hash = Polyval::new(key);
    hash.update(a);
    hash.update(b);
    hash.finalize()
}
```

with the proof

```antt
in_two-returns known =
    let first = known.update.ensures.value in
    let second = rw first at known.update-2.ensures.value in
    rw (known.finalize.ensures.value, second, known.new-hash.ensures.value, absorb-append dot _ _ _ _) refl
```

`polyval H X`, RFC 8452's POLYVAL, is the 16 bytes of `absorb dot` of the blocks from a sum of 0. For GHASH, the
example's `ghash_of` shows the tag of `new`, `update_padded` and `finalize` proved equal to `ghash key (pad data)` of
`Rattle.ghash.specs.Nist`:

```antt
ghash_of-returns known =
    let tag = tag-is known.args.key.now known.args.data.now known.ranges.key-length
      (bytes-of-items known.args.key.now known.ranges.key-items) (bytes-of-items known.args.data.now known.ranges.data-items) in
    rw (known.finalize.ensures.value, known.update_padded.ensures.value, known.new-hash.ensures.value) tag
```

`appendix-a` (`Rattle.ghash.specs.Lemmas.AppendixA`) says that `polyval H X` is Appendix A's GHASH of the reversed
key and blocks, for a crate that defines POLYVAL that way.
