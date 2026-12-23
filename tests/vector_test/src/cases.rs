// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sha2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The digests of one line of the test file, one after the other. tests/oracle compiles this file too, against the Rust
// crate, so both programs make the same calls.

use crate::bytes;
use sha2::block_api;
use sha2::{Digest, Sha224, Sha256, Sha384, Sha512, Sha512_224, Sha512_256};

/// The hash functions, in the order of their numbers in the test file
pub const COUNT: u64 = 6;

pub fn digests(kind: u8, hash: u64, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    if kind == b'b' {
        return if hash < 2 { blocks256(&data, seed) } else { blocks512(&data, seed) };
    }
    let cuts = bytes::cuts(seed, len);
    let piece = (seed % 300 + 1) as usize;
    match hash {
        0 => cases224(kind, &data, &cuts, seed, piece),
        1 => cases256(kind, &data, &cuts, seed, piece),
        2 => cases384(kind, &data, &cuts, seed, piece),
        3 => cases512(kind, &data, &cuts, seed, piece),
        4 => cases512_224(kind, &data, &cuts, seed, piece),
        _ => cases512_256(kind, &data, &cuts, seed, piece),
    }
}

/// For one hash function, the kinds of line:
///
/// - `w`: one message at once, in three ways
/// - `p`: the message in pieces, with copies of the hasher that go on in another way, three times by the same hasher
/// - `s`: the message in pieces of one length from 1 to 300 bytes
macro_rules! cases {
    ($name:ident, $hasher:ident) => {
        fn $name(kind: u8, data: &[u8], cuts: &[usize], seed: u64, piece: usize) -> Vec<u8> {
            let mut out: Vec<u8> = Vec::new();
            if kind == b'w' {
                out.extend_from_slice(&$hasher::digest(data)[..]);
                out.extend_from_slice(&$hasher::new_with_prefix(data).finalize()[..]);
                let mut hasher = $hasher::default();
                hasher.update(data);
                out.extend_from_slice(format!("{:?} {}", hasher, $hasher::output_size()).as_bytes());
                out.extend_from_slice(&hasher.finalize()[..]);
            } else if kind == b'p' {
                let mut hasher = $hasher::new();
                let mut digest = $hasher::digest(b"");
                for round in 0..3 {
                    let mut from = 0;
                    for (i, &to) in cuts.iter().enumerate() {
                        hasher.update(&data[from..to]);
                        from = to;
                        if (seed >> i) % 4 == round {
                            let mut other = hasher.clone();
                            other.update(&data[..to / 2]);
                            out.extend_from_slice(&other.chain_update("another ending").finalize()[..]);
                        }
                    }
                    match round {
                        0 => digest = hasher.finalize_reset(),
                        1 => hasher.finalize_into_reset(&mut digest),
                        _ => hasher.clone().finalize_into(&mut digest),
                    }
                    out.extend_from_slice(&digest[..]);
                }
                hasher.reset();
                out.extend_from_slice(&hasher.finalize()[..]);
            } else {
                let mut hasher = $hasher::new();
                for chunk in data.chunks(piece) {
                    hasher.update(chunk);
                }
                out.extend_from_slice(&hasher.finalize()[..]);
            }
            out
        }
    };
}

cases!(cases224, Sha224);
cases!(cases256, Sha256);
cases!(cases384, Sha384);
cases!(cases512, Sha512);
cases!(cases512_224, Sha512_224);
cases!(cases512_256, Sha512_256);

/// `b`: the compression function of SHA-256 alone, from any state
fn blocks256(data: &[u8], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut state = [0u32; 8];
    for word in state.iter_mut() {
        *word = random.next() as u32;
    }
    let mut blocks: Vec<[u8; 64]> = Vec::new();
    for chunk in data.chunks_exact(64) {
        let mut block = [0u8; 64];
        block.copy_from_slice(chunk);
        blocks.push(block);
    }
    block_api::compress256(&mut state, &blocks);
    let mut out: Vec<u8> = Vec::new();
    for word in state {
        out.extend_from_slice(&word.to_be_bytes());
    }
    out
}

/// The same for SHA-512
fn blocks512(data: &[u8], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut state = [0u64; 8];
    for word in state.iter_mut() {
        *word = random.next();
    }
    let mut blocks: Vec<[u8; 128]> = Vec::new();
    for chunk in data.chunks_exact(128) {
        let mut block = [0u8; 128];
        block.copy_from_slice(chunk);
        blocks.push(block);
    }
    block_api::compress512(&mut state, &blocks);
    let mut out: Vec<u8> = Vec::new();
    for word in state {
        out.extend_from_slice(&word.to_be_bytes());
    }
    out
}
