// Copyright 2026 The polyval-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases with the answers of the Rust crates polyval 0.7.3 and ghash 0.6.0, one a line, to the file named
// on the command line. Every value is hexadecimal, "-" is no bytes:
//
//   mul A B : A × B × x^-128, of FieldElement      mulx A : A times x
//   polyval K D : the tag after update(D)         polyval_padded K D : the tag after update_padded(D)
//   polyval_mixed K D E : update(D), update_padded(E), finalize_reset, update_padded(D), finalize: both tags
//   and the same three for ghash, whose mixed case takes the first tag of a clone, since GHash has no reset.

use ghash::GHash;
use polyval::hazmat::FieldElement;
use polyval::universal_hash::{KeyInit, UniversalHash};
use polyval::Polyval;
use std::fmt::Write as _;
use std::io::Write as _;

struct Mix(u64);

impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
    // A block that is random, sparse, dense, zero or one bit
    fn block(&mut self) -> [u8; 16] {
        let mut b = [0u8; 16];
        match self.next() % 6 {
            0 => {}
            1 => b[(self.next() % 16) as usize] = 1 << (self.next() % 8),
            2 => b = [0xff; 16],
            3 => {
                for x in b.iter_mut() {
                    *x = (self.next() & self.next() & self.next()) as u8;
                }
            }
            _ => b.copy_from_slice(&self.bytes(16)),
        }
        b
    }
}

fn hex(out: &mut String, b: &[u8]) {
    if b.is_empty() {
        out.push('-');
    }
    for x in b {
        write!(out, "{:02x}", x).unwrap();
    }
}

fn blocks(d: &[u8]) -> Vec<polyval::Block> {
    d.chunks(16).map(|c| polyval::Block::try_from(c).unwrap()).collect()
}

fn line(out: &mut String, op: &str, args: &[&[u8]], results: &[&[u8]]) {
    out.push_str(op);
    for a in args {
        out.push(' ');
        hex(out, a);
    }
    out.push_str(" :");
    for r in results {
        out.push(' ');
        hex(out, r);
    }
    out.push('\n');
}

macro_rules! hashes {
    ($out:expr, $m:expr, $T:ty, $name:literal, $padded:literal, $mixed:literal, $first:expr) => {{
        let k = $m.block();
        let n = ($m.next() % 41) as usize;
        let mut d = Vec::new();
        for _ in 0..n {
            d.extend_from_slice(&$m.block());
        }
        let mut h = <$T>::new(&k.into());
        h.update(&blocks(&d));
        line($out, $name, &[&k, &d], &[&h.finalize()]);
        let len = ($m.next() % 300) as usize;
        let e = if $m.next() % 4 == 0 { vec![0u8; len] } else { $m.bytes(len) };
        let mut h = <$T>::new(&k.into());
        h.update_padded(&e);
        line($out, $padded, &[&k, &e], &[&h.finalize()]);
        let mut h = <$T>::new(&k.into());
        h.update(&blocks(&d));
        h.update_padded(&e);
        let first = $first(&mut h);
        h.update_padded(&d);
        line($out, $mixed, &[&k, &d, &e], &[&first, &h.finalize()]);
    }};
}

fn main() {
    let path = std::env::args().nth(1).expect("a file to write");
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut out = String::new();
    let mut m = Mix(0x706f_6c79_7661_6c21);
    // One bit times one bit, for every pair of places that are 3 apart, and a few constants
    for i in 0..128usize {
        for j in (i % 3..128).step_by(3) {
            let a = FieldElement::from(1u128 << i);
            let b = FieldElement::from(1u128 << j);
            line(&mut out, "mul", &[&<[u8; 16]>::from(a), &<[u8; 16]>::from(b)], &[&<[u8; 16]>::from(a * b)]);
        }
        let a = FieldElement::from(1u128 << i);
        line(&mut out, "mulx", &[&<[u8; 16]>::from(a)], &[&<[u8; 16]>::from(a.mulx())]);
    }
    for _ in 0..200_000 {
        let a = m.block();
        let b = m.block();
        let p = FieldElement::from(a) * FieldElement::from(b);
        line(&mut out, "mul", &[&a, &b], &[&<[u8; 16]>::from(p)]);
    }
    for _ in 0..20_000 {
        let a = m.block();
        line(&mut out, "mulx", &[&a], &[&<[u8; 16]>::from(FieldElement::from(a).mulx())]);
    }
    for _ in 0..20_000 {
        hashes!(&mut out, m, Polyval, "polyval", "polyval_padded", "polyval_mixed", |h: &mut Polyval| h.finalize_reset());
        hashes!(&mut out, m, GHash, "ghash", "ghash_padded", "ghash_mixed", |h: &mut GHash| h.clone().finalize());
    }
    std::fs::File::create(&path).unwrap().write_all(out.as_bytes()).unwrap();
    eprintln!("{} cases", out.lines().count());
}
