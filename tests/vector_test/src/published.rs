// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sha2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Digests that others published. The messages and digests of `KNOWN` and `REPEATED` are the SHA-2 tests of OpenSSL's
// test/recipes/30-test_evp_data/evpmd_sha.txt: NIST's examples for FIPS 180-4 and vectors of its SHS CAVP.

use sha2::{Digest, Sha224, Sha256, Sha384, Sha512, Sha512_224, Sha512_256};

/// The hash function's number as in `cases.rs`, the message in hexadecimal, and the digest
const KNOWN: [(u64, &str, &str); 22] = [
    (0, "616263", "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7"),
    (0, "6162636462636465636465666465666765666768666768696768696a68696a6b696a6b6c6a6b6c6d6b6c6d6e6c6d6e6f6d6e6f706e6f7071", "75388b16512776cc5dba5da1fd890150b0c6455cb4f58b1952522525"),
    (1, "616263", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
    (1, "6162636462636465636465666465666765666768666768696768696a68696a6b696a6b6c6a6b6c6d6b6c6d6e6c6d6e6f6d6e6f706e6f7071", "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"),
    (2, "616263", "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"),
    (2, "61626364656667686263646566676869636465666768696a6465666768696a6b65666768696a6b6c666768696a6b6c6d6768696a6b6c6d6e68696a6b6c6d6e6f696a6b6c6d6e6f706a6b6c6d6e6f70716b6c6d6e6f7071726c6d6e6f707172736d6e6f70717273746e6f707172737475", "09330c33f71147e83d192fc782cd1b4753111b173b3b05d22fa08086e3b0f712fcc7c71a557e2db966c3e9fa91746039"),
    (3, "616263", "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"),
    (3, "61626364656667686263646566676869636465666768696a6465666768696a6b65666768696a6b6c666768696a6b6c6d6768696a6b6c6d6e68696a6b6c6d6e6f696a6b6c6d6e6f706a6b6c6d6e6f70716b6c6d6e6f7071726c6d6e6f707172736d6e6f70717273746e6f707172737475", "8e959b75dae313da8cf4f72814fc143f8f7779c6eb9f7fa17299aeadb6889018501d289e4900f7e4331b99dec4b5433ac7d329eeb6dd26545e96e55b874be909"),
    (4, "", "6ed0dd02806fa89e25de060c19d3ac86cabb87d6a0ddd05c333b84f4"),
    (4, "cf", "4199239e87d47b6feda016802bf367fb6e8b5655eff6225cb2668f4a"),
    (4, "ca2d", "392b99b593b85e147f031986c2a9edfdb4ffd9f24c77c452d339c9fc"),
    (4, "6963446913771410", "21f6c373637e6a5e89d6e88811110c5c3fa12e497144912914c546e1"),
    (4, "44c6c75e377f21fc9cd7c164ca5c4cb82c5538a58dfb323992e6bcf588c61b246053706bf88725a09d0a8adfcdeec0db419cd7732b0e3386bc3f3407e9e016546f4d15c314bfd57e30c302926deb3342cbc315a1e706c5607c127de42a9a739b", "b9b62986eebdb35c88b12e0257537a05394ef5a16fad01c2fec57d6f"),
    (4, "616263", "4634270f707b6a54daae7530460842e20e37ed265ceee9a43e8924aa"),
    (4, "61626364656667686263646566676869636465666768696a6465666768696a6b65666768696a6b6c666768696a6b6c6d6768696a6b6c6d6e68696a6b6c6d6e6f696a6b6c6d6e6f706a6b6c6d6e6f70716b6c6d6e6f7071726c6d6e6f707172736d6e6f70717273746e6f707172737475", "23fec5bb94d60b23308192640b0c453335d664734fe40e7268674af9"),
    (5, "", "c672b8d1ef56ed28ab87c3622c5114069bdd3ad7b8f9737498d0c01ecef0967a"),
    (5, "fa", "c4ef36923c64e51e875720e550298a5ab8a3f2f875b1e1a4c9b95babf7344fef"),
    (5, "74e4", "0c994228b8d3bd5ea5b5259157a9bba7a193118ad22817e6fbed2df1a32a4148"),
    (5, "b4e2e8501f54be91", "d25265bf9cbc0dd2f108a2f5e8f69db7d15e5b8fe9100fe887dae20b6e054fe8"),
    (5, "63188781f4e9cbd1e89a54a65da053b93722e1106f00f024ad1582421ab919326f8a6e17536d6596e3cf413a9231141733e37aae540f8711cefafe489a87c4f2e6fd942f6809f3bef3076763487de48c2ee88733c5bc870617a668c6f01471ed", "91a8e285029085e224987078066486b6c605cbac27e49e84f4639710ddd05d33"),
    (5, "616263", "53048e2681941ef99b2e29b76b4c7dabe4c2d0c634fc6d46e0e2f13107e7af23"),
    (5, "61626364656667686263646566676869636465666768696a6465666768696a6b65666768696a6b6c666768696a6b6c6d6768696a6b6c6d6e68696a6b6c6d6e6f696a6b6c6d6e6f706a6b6c6d6e6f70716b6c6d6e6f7071726c6d6e6f707172736d6e6f70717273746e6f707172737475", "3928e184fb8690f840da3988121d31be65cb9d3ef83ee6146feac861e19b563a"),
];

/// Messages of many bytes: the hash function, then the byte, how many copies of it make a piece and how many pieces,
/// and again for a second part, and then the digest
const REPEATED: [(u64, u8, usize, usize, usize, usize, &str); 4] = [
    (0, b'a', 64, 15625, 0, 0, "20794655980c91d8bbb4c1ea97618a4bf03f42581948b2ee4ee7ad67"),
    (1, b'a', 288, 3472, 64, 1, "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"),
    (2, b'a', 64, 15625, 0, 0, "9d0e1809716474cb086e834e310a4a1ced149e9c00f248527972cec5704c2a5b07b8b3dc38ecc4ebae97ddd87f3d8985"),
    (3, b'a', 288, 3472, 64, 1, "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973ebde0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b"),
];
fn hex(bytes: &[u8]) -> Vec<u8> {
    let digits = b"0123456789abcdef";
    let mut out: Vec<u8> = Vec::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize]);
        out.push(digits[(byte & 15) as usize]);
    }
    out
}

fn digit(byte: u8) -> u8 {
    if byte < b'a' { byte - b'0' } else { byte - b'a' + 10 }
}

fn unhex(text: &str) -> Vec<u8> {
    let digits = text.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i + 1 < digits.len() {
        out.push(digit(digits[i]) * 16 + digit(digits[i + 1]));
        i += 2;
    }
    out
}

/// The digest of the pieces, by the hash function with this number
fn digest_of(hash: u64, pieces: &[&[u8]]) -> Vec<u8> {
    macro_rules! run {
        ($hasher:ident) => {{
            let mut hasher = $hasher::new();
            for piece in pieces {
                hasher.update(piece);
            }
            hasher.finalize()[..].to_vec()
        }};
    }
    match hash {
        0 => run!(Sha224),
        1 => run!(Sha256),
        2 => run!(Sha384),
        3 => run!(Sha512),
        4 => run!(Sha512_224),
        _ => run!(Sha512_256),
    }
}

fn same(what: usize, digest: &[u8], wanted: &str) -> usize {
    if hex(digest) == wanted.as_bytes() {
        0
    } else {
        println!("wrong: published digest {}", what);
        1
    }
}

/// 16 MiB of pseudorandom bytes, with the byte 42 after each 1024 (the Rust crate's tests/mod.rs, `sha256_rand` and
/// `sha512_rand`)
fn random_16mib(hash: u64) -> Vec<u8> {
    let mut pieces: Vec<Vec<u8>> = Vec::new();
    let (mut x, mut y, mut z, mut w) = (0x0787_3b4au32, 0xfaab_8ffeu32, 0x1745_980fu32, 0xb0ad_b4f3u32);
    let mut buffer = [0u8; 1024];
    for _ in 0..16 * 1024 {
        for chunk in buffer.chunks_exact_mut(4) {
            let t = x ^ (x << 11);
            x = y;
            y = z;
            z = w;
            w = w ^ (w >> 19) ^ (t ^ (t >> 8));
            chunk.copy_from_slice(&w.to_le_bytes());
        }
        pieces.push(buffer.to_vec());
        pieces.push(vec![42]);
    }
    let mut all: Vec<&[u8]> = Vec::new();
    for piece in &pieces {
        all.push(piece);
    }
    digest_of(hash, &all)
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    let mut i = 0;
    for (hash, message, digest) in KNOWN {
        let bytes = unhex(message);
        wrong += same(i, &digest_of(hash, &[&bytes]), digest);
        i += 1;
    }
    for (hash, byte, copies, count, copies2, count2, digest) in REPEATED {
        let first = vec![byte; copies];
        let second = vec![byte; copies2];
        let mut pieces: Vec<&[u8]> = Vec::new();
        for _ in 0..count {
            pieces.push(&first);
        }
        for _ in 0..count2 {
            pieces.push(&second);
        }
        wrong += same(i, &digest_of(hash, &pieces), digest);
        i += 1;
    }
    wrong += same(i, &random_16mib(1), "45f51fead87328fe837a86f4f1ac0eb15116ab1473adc0423ef86c62eb2320c7");
    wrong += same(
        i + 1,
        &random_16mib(3),
        "9084d75a7c0721541d737b6171eb465dc9ba08a119a182a8508484aa27a176cde7c2103b108393eb024493ced4aac56be6f57222cac41b801f11494886264997",
    );
    (wrong, i + 2)
}
