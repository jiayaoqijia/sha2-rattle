// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sha2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `sha2` 0.11.3 gives.
//!
//! A line is `KIND HASH PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. HASH is the
//! number of the hash function in `cases.rs`. PATTERN, SEED and LENGTH name the message and its pieces (`bytes.rs`).
//! The kinds are in `cases.rs`: `w` a whole message, `p` random pieces, `s` pieces of one length, `b` blocks.

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261223 };

    let mut lengths: Vec<usize> = (0..=600).collect();
    lengths.extend([65_535, 65_536, 65_537, (1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..200 {
        lengths.push((600 + random.next() % 20_000) as usize);
    }
    for len in lengths {
        for hash in 0..cases::COUNT {
            for kind in [b'w', b'p', b's', b'b'] {
                let pattern = random.next() % 5;
                let seed = random.next();
                write!(out, "{} {hash} {pattern} {seed} {len} ", kind as char).unwrap();
                for byte in cases::digests(kind, hash, pattern, seed, len) {
                    write!(out, "{byte:02x}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
