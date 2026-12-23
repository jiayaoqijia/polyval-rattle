// Copyright 2026 The polyval-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

// The Rust crates, behind the signatures of the port: keys and blocks as plain arrays.
mod api {
    use polyval::universal_hash::UniversalHash;

    pub struct Polyval(polyval::Polyval);
    pub struct GHash(ghash::GHash);

    fn blocks(b: &[[u8; 16]]) -> &[polyval::Block] {
        polyval::Block::cast_slice_from_core(b)
    }

    impl Polyval {
        pub fn new(h: &[u8; 16]) -> Polyval {
            Polyval(polyval::Polyval::new(&(*h).into()))
        }
        pub fn update(&mut self, b: &[[u8; 16]]) {
            self.0.update(blocks(b))
        }
        pub fn update_padded(&mut self, d: &[u8]) {
            self.0.update_padded(d)
        }
        pub fn finalize(self) -> [u8; 16] {
            self.0.finalize().into()
        }
    }

    impl GHash {
        pub fn new(h: &[u8; 16]) -> GHash {
            GHash(ghash::GHash::new(&(*h).into()))
        }
        pub fn update(&mut self, b: &[[u8; 16]]) {
            self.0.update(blocks(b))
        }
        pub fn finalize(self) -> [u8; 16] {
            self.0.finalize().into()
        }
    }
}

fn main() {
    times::all();
}
