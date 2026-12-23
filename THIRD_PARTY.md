# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crates `polyval` and `ghash`

By the RustCrypto developers, under the [MIT](licenses/polyval/LICENSE-MIT) or the [Apache
2.0](licenses/polyval/LICENSE-APACHE) license ([`ghash`'s copies](licenses/ghash)).

| Files | Follow |
|:--|:--|
| `polyval/src/lib.rt` | `src/backend/soft.rs` of `polyval` 0.7.3: `bmul64` with its masks, Karatsuba's products with reversed words, the Montgomery reduction and `mulx`; `src/lib.rs` and `src/field_element.rs`: the interface |
| `ghash/src/lib.rt` | `src/lib.rs` of `ghash` 0.6.0: the key H reversed and times x, and blocks and tags reversed |

`tests/oracle` and `bench/rust` depend on the crates, and `cargo` downloads them. No copy of them is in this
repository.

## BearSSL

`bmul64` is Thomas Pornin's, from `ghash_ctmul64.c` of [BearSSL](https://bearssl.org), under the MIT license. It comes
by way of the crate, which says so.

## openssl-rattle

[`ghash/specs/Nist.antt`](ghash/specs/Nist.antt) is a copy of `crypto/ghash/specs/Nist.antt` of
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/331dda2), under the GNU General Public License,
version 3: GHASH as NIST SP 800-38D defines it. [`polyval/lemmas/Checks.antt`](polyval/lemmas/Checks.antt) is its
`crypto/ghash/proofs/Checks.antt`, unchanged. [`ghash/lemmas/Times.antt`](ghash/lemmas/Times.antt) is its
`crypto/ghash/proofs/Field.antt`, the laws of the standard's product, with the module names changed and the lemmas on
powers of H left out. Nothing else of it is used.

## aes-gcm-siv-rattle

`byte_reverse`, `mulX_GHASH` and `reversed` in [`ghash/lemmas/AppendixA.antt`](ghash/lemmas/AppendixA.antt) are the
definitions of `gcm_siv/specs/Rfc.antt` of [aes-gcm-siv-rattle](https://github.com/jiayaoqijia/aes-gcm-siv-rattle) at
commit `1896470`, under the GNU General Public License, version 3, so that its POLYVAL can cite `appendix-a`.

## leanVM-rattle

Four proof files are copies of [leanVM-rattle](https://github.com/jiayaoqijia/leanVM-rattle/tree/62a60f99a06b962709835718293e734a99d0f3fb)
at commit `62a60f9`, under the GNU General Public License, version 3, with only their module names changed: from its
`antt/encoder/verifier`, `proofs/Digits.antt`, `proofs/Low.antt`, `proofs/Product.antt` and `proofs/Reversed.antt` are
[`polyval/proofs`](polyval/proofs)' files of the same names, and `specs/Steps.antt` is
[`polyval/specs/Steps.antt`](polyval/specs/Steps.antt). They prove that BearSSL's `bmul64`, with these masks, gives
the carry-less product of two words, and how its high half comes from the reversed words. The definition of
`carryless_from` in `polyval/specs/Lib.antt` is leanVM-rattle's too.

That definition follows `K.clmul` of the Lean specification of [leanVM](https://github.com/leanEthereum/leanVM), copyright
(c) 2026 leanEthereum, under the [MIT](licenses/leanVM/LICENSE-MIT) or the [Apache 2.0](licenses/leanVM/LICENSE-APACHE)
license.

## The standards

The definitions in `polyval/specs/Lib.antt` follow section 3 and Appendix A of [RFC
8452](https://www.rfc-editor.org/rfc/rfc8452), and the example uses its vector. `ghash/specs/Nist.antt` follows NIST
[SP 800-38D](https://csrc.nist.gov/pubs/sp/800/38/d/final).

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
