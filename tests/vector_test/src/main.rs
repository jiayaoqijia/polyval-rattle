// Copyright 2026 The polyval-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use ghash::GHash;
use polyval::{FieldElement, Polyval};

fn digit(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

// The bytes of the hexadecimal word at `from`, and where the next word starts
fn word(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut i = from;
    let mut bytes = Vec::new();
    if data[i] == b'-' {
        return (bytes, i + 2);
    }
    while i + 1 < data.len() && data[i] != b' ' && data[i] != b'\n' {
        bytes.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (bytes, i + 1)
}

fn block(v: &[u8]) -> [u8; 16] {
    let mut b = [0u8; 16];
    b.copy_from_slice(&v[..16]);
    b
}

fn blocks(d: &[u8]) -> Vec<[u8; 16]> {
    let mut all = Vec::new();
    let mut i = 0;
    while i + 16 <= d.len() {
        all.push(block(&d[i..]));
        i += 16;
    }
    all
}

fn answer(op: &[u8], args: &[Vec<u8>]) -> Vec<[u8; 16]> {
    match op {
        b"mul" => {
            let a = FieldElement::from_bytes(block(&args[0]));
            let b = FieldElement::from_bytes(block(&args[1]));
            vec![a.mul(b).to_bytes()]
        }
        b"mulx" => vec![FieldElement::from_bytes(block(&args[0])).mulx().to_bytes()],
        b"polyval" => {
            let mut h = Polyval::new(&block(&args[0]));
            h.update(&blocks(&args[1]));
            vec![h.finalize()]
        }
        b"polyval_padded" => {
            let mut h = Polyval::new(&block(&args[0]));
            h.update_padded(&args[1]);
            vec![h.finalize()]
        }
        b"polyval_mixed" => {
            let mut h = Polyval::new(&block(&args[0]));
            h.update(&blocks(&args[1]));
            h.update_padded(&args[2]);
            let first = h.finalize_reset();
            h.update_padded(&args[1]);
            vec![first, h.finalize()]
        }
        b"ghash" => {
            let mut h = GHash::new(&block(&args[0]));
            h.update(&blocks(&args[1]));
            vec![h.finalize()]
        }
        b"ghash_padded" => {
            let mut h = GHash::new(&block(&args[0]));
            h.update_padded(&args[1]);
            vec![h.finalize()]
        }
        b"ghash_mixed" => {
            let mut h = GHash::new(&block(&args[0]));
            h.update(&blocks(&args[1]));
            h.update_padded(&args[2]);
            let first = h.clone().finalize();
            h.update_padded(&args[1]);
            vec![first, h.finalize()]
        }
        _ => {
            println!("unknown operation");
            std::process::exit(2);
        }
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed: u64 = 0;
    let mut failed: u64 = 0;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let mut end = from;
        while data[end] != b' ' {
            end += 1;
        }
        let op = &data[from..end];
        let mut at = end + 1;
        let mut args = Vec::new();
        while data[at] != b':' {
            let (v, next) = word(&data, at);
            args.push(v);
            at = next;
        }
        at += 2;
        let results = answer(op, &args);
        let mut same = true;
        let mut i = 0;
        loop {
            let (expected, next) = word(&data, at);
            same = same && i < results.len() && expected.as_slice() == &results[i][..];
            i += 1;
            at = next;
            if data[next - 1] == b'\n' {
                break;
            }
        }
        if same && i == results.len() {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}", line);
            }
        }
        from = at;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
