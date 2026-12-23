# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## openssl-rattle

By the same author, under the GNU General Public License, version 3. Its proved SHA-256 and SHA-512 are copied from
[commit 00ddabe](https://github.com/jiayaoqijia/openssl-rattle/tree/00ddabe19060a1f93ac50181524127a73b81368f/crypto),
without a change:

| Files here | Copied from |
|:--|:--|
| `sha256/` | `crypto/sha256/`: the definition of SHA-224 and SHA-256 after FIPS 180-4, `SHA256_CTX`, `SHA224_Init`, `SHA256_Init`, `SHA256_Update`, `SHA256_Final`, `sha256_block_data_order`, and their proofs |
| `sha512/` | `crypto/sha512/`: the same for SHA-384, SHA-512, SHA-512/224 and SHA-512/256 |

openssl-rattle also has `crypto/sha`, ports of OpenSSL's C code for SHA-1, SHA-2 and SHA-3 that are memory safe and
unproved. Nothing of it is copied here. The packages `sha256/` and `sha512/` are all that this library uses to hash.

`sha2/src/digest.rt`, `sha2/proofs/Messages.antt`, `tests/vector_test/src/bytes.rs`, `tests/vector_test/src/cases.rs`,
`tests/vector_test/src/main.rs`, `tests/oracle/src/main.rs` and `bench/src/times.rs` follow the files of the same
names in [sha1-rattle](https://github.com/jiayaoqijia/sha1-rattle), by the same author, under the same license, and
have its copyright line.

## OpenSSL

Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). The code of
`sha256/src/lib.rt` and `sha512/src/lib.rt` is a modified port of OpenSSL's `crypto/sha/sha256.c` and
`crypto/sha/sha512.c`, with the structure of `include/crypto/md32_common.h`, and says so at its top.

## The Rust crates `sha2` and `digest`

By the RustCrypto developers, under the [MIT](licenses/sha2/LICENSE-MIT) or
[Apache-2.0](licenses/sha2/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `sha2/src/digest.rt` | The names and signatures of the trait `Digest` in `digest` 0.11.3 |
| `sha2/src/hashers256.rt`, `sha2/src/hashers512.rt`, `sha2/src/block_api.rt` | The names, signatures and `Debug` text of the six hashers and of `block_api::compress256` and `compress512` in `sha2` 0.11.3 |
| `tests/vector_test/src/published.rs` | The test with 16 MiB of `sha2`'s `tests/mod.rs` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Test vectors

`tests/vector_test/src/published.rs` has the SHA-2 tests of OpenSSL's `test/recipes/30-test_evp_data/evpmd_sha.txt`,
under the Apache License 2.0, as openssl-rattle has them. They are NIST's examples for FIPS 180-4 and vectors of its
SHS CAVP.

## Standards

The definitions in `sha256/specs/Fips.antt` and `sha512/specs/Fips.antt` were written from
[FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final), which is in the public domain in the United States.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
