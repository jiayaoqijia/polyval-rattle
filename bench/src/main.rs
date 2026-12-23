// Copyright 2026 The polyval-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

mod api {
    pub use ghash::GHash;
    pub use polyval::Polyval;
}

fn main() {
    times::all();
}
