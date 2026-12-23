<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">sha2-rattle</h1>

<p align="center">
  <strong>SHA-224, SHA-256, SHA-384 and SHA-512, proved equal to FIPS 180-4 however the message is cut</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/hashes/tree/master/sha2"><code>sha2</code></a> of RustCrypto, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20sha2%200.11.3-19%2C368%20cases-blue" alt="tested against sha2 0.11.3: 19,368 cases" /></a>
  <a href="#benchmarks"><img src="https://img.shields.io/badge/SHA--NI-not%20used-orange" alt="SHA-NI: not used" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/hashes/tree/master/sha2"><img src="https://img.shields.io/badge/port%20of-sha2-dea584?logo=rust&amp;logoColor=white" alt="port of: sha2" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** for each of `Sha224`, `Sha256`, `Sha384`, `Sha512`, `Sha512_224` and `Sha512_256`, every way to cut a
> message into pieces and every order of `new`, `update`, `chain_update`, `clone`, `reset`, `finalize`,
> `finalize_reset` and the others gives the digest of the whole message as FIPS 180-4 defines it; `digest` and
> `new_with_prefix` too; `block_api::compress256` and `compress512` give the hash value after the blocks from any
> state. No function panics or fails to end, for any input. **Only tested:** that the bytes and the `Debug` text are
> the crate's, in 19,368 cases of random pieces, and 28 published digests of NIST and OpenSSL. **Missing:** a path with
> the SHA instructions (SHA-NI), since Rattle has none of them, and the crate's AVX2 path for SHA-512. On a machine
> without SHA-NI, SHA-256 [took](#benchmarks) 0.8 times as long as the crate and SHA-512 1.25 times; with SHA-NI the
> crate's SHA-256 is several times faster.
> Also missing: the traits of `digest` other than `Digest`, serializing a hasher's state, and `zeroize`.
> **Limits:** the length counts modulo 2^64 bytes for SHA-224 and SHA-256 and 2^128 bytes for the others, and FIPS
> 180-4 defines digests only below 2^61 and 2^125 bytes, so above that the contracts say nothing of the standard;
> nothing is proved about time.

This library computes the SHA-2 digests with the interface of the Rust crate, so the message may come at once or in
pieces of any size.

```rust
use sha2::{Digest, Sha256, Sha512};

// A file that comes in three reads
let mut hasher = Sha256::new();
hasher.update(b"a");
hasher.update(b"b");
hasher.update(b"c");
let digest: [u8; 32] = hasher.finalize();
assert!(digest[..4] == [0xba, 0x78, 0x16, 0xbf]);

// The same at once, and SHA-512
assert!(Sha256::digest(b"abc") == digest);
let long: [u8; 64] = Sha512::digest(b"abc");
```

| Claim | Basis |
|:--|:--|
| The digest is the one that [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final) defines, for every message of whole bytes below the standard's limit and every way to cut it into pieces | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate in 19,368 cases, and 28 published digests | **Tested** |
| It is as fast as the Rust crate | **Not for SHA-512** (1.25 times slower), nor for SHA-256 with SHA-NI; see [Benchmarks](#benchmarks) |
| The time of a call doesn't depend on the message | **No claim** |

**Where it comes from.** The hashing itself is the proved SHA-256 and SHA-512 of
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/00ddabe19060a1f93ac50181524127a73b81368f/crypto),
by the same author, copied without a change into [`sha256`](sha256) and [`sha512`](sha512): the definition of FIPS
180-4, the compression functions, the buffer and the padding, with their proofs. What is new here is the crate's
interface over them, in [`sha2`](sha2), with the proof that its contracts follow from those of the copied packages.
[HACL*](https://github.com/hacl-star/hacl-star) has a verified SHA-2 in C, with its specification in F*.

## Features

- **The interface of `sha2` 0.11.3**: `Sha224`, `Sha256`, `Sha384`, `Sha512`, `Sha512_224` and `Sha512_256`, with
  `new`, `update`, `chain_update`, `finalize`, `finalize_into`, `finalize_reset`, `finalize_into_reset`, `reset`,
  `output_size`, `digest` and `new_with_prefix` of the trait `Digest`, and `Clone`, `Default` and `Debug`.
- **`block_api::compress256` and `compress512`**, the compression functions by themselves.
- **Proved from a short definition** that has the section numbers of the standard.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`.
Rattle has no package manager and no binary release, so build its compiler from source first. That takes four to six
hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/sha2-rattle.git
cd sha2-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/sha2.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/sha2.txt

# Time it, here and in Rust
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "sha2_rattle")
local_path_override(module_name = "sha2_rattle", path = "../sha2-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@sha2_rattle//sha2",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of SHA-256 and of SHA-512 on numbers and lists of bytes, [`sha256/specs/Fips.antt`](sha256/specs/Fips.antt)
and [`sha512/specs/Fips.antt`](sha512/specs/Fips.antt), with the section of FIPS 180-4 next to each part:

```
-- 6.2.2, step 1: the words of a block
schedule (suc t) m = schedule t m ++ [ cond (ltb t 16) (word_at m t) (expand (schedule t m) t) ]

-- Step 4: the next hash value, and the hash value after n blocks
compress hash m = sums (rounds 64 (schedule 64 m) hash) hash
hash iv bytes (suc n) = compress (hash iv bytes n) (block bytes n)

digest iv message = bytes_of (hash iv (pad message) (length (pad message) / 64))
sha224 message = take 28 (digest iv224 message)
```

```mermaid
flowchart LR
    src["<b>sha2/src</b><br/>the crate's interface"] --> rattle["<b>rattle</b><br/>the compiler"]
    copied["<b>sha256, sha512</b><br/>copied, proved"] --> rattle
    specs["<b>specs</b><br/>FIPS 180-4 as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher by the message that it has got: `after256 iv message` (or `after512`) is the hasher after
that message, in whatever pieces it came, as [`sha2/specs/State.antt`](sha2/specs/State.antt) defines it.

| Function | Promise |
|:--|:--|
| `new`, `default`, `reset` | The hasher is `after []` |
| `update`, `chain_update` | From `after message` it becomes `after (message ++ bytes)` |
| `new_with_prefix` | The hasher is `after bytes` |
| `finalize`, `finalize_into` | From `after message` they give the digest of `message`: `sha224`, `sha256`, `sha384`, `sha512`, `sha512_224` or `sha512_256` |
| `finalize_reset`, `finalize_into_reset` | The same, and the hasher is `after []` again |
| `digest` | The digest of `bytes` |
| `clone` | The same hasher |
| `output_size` | 28, 32, 48, 64, 28 or 32 |
| `block_api::compress256`, `compress512` | The hash value after these blocks, [`compress_all256`, `compress_all512`](sha2/specs/State.antt) |

So a message cut into any pieces has the digest of the whole. The length that a hasher keeps wraps at 2^64 bytes for
SHA-224 and SHA-256 and at 2^128 bytes for the others, as in the copied packages, and the definition goes on with the
wrapped length. FIPS 180-4 defines the digests only for fewer than 2^64 and 2^128 bits, that is below 2^61 and 2^125
bytes. Below that, the contracts are the standard. Above it they still hold, but say nothing of the standard.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the two `Fips.antt` with the standard, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** The source has no branch, early end or address that depends on the bytes of
the message, only on its length: that holds for the source, and the time of the compiled code is neither proved nor
measured. The compiler behind Rattle, rustc, can add branches that the source lacks. The hasher isn't overwritten
when it goes away either. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, counted with the specifications and lemmas as proofs:

| Package | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `sha2`, new | 449 | 125 | 266 |
| `sha256`, copied | 213 | 148 | 939 |
| `sha512`, copied | 276 | 182 | 1,086 |

The new part is short because the copied packages already say what a context holds after a message. The proofs here
show that a hasher of the crate is such a context, and that the compression function on one block is the
definition's.

## Design

```mermaid
flowchart LR
    msg["pieces of<br/>the message"] --> hasher["<b>Sha256</b>, <b>Sha512</b> …<br/>the crate's interface"]
    hasher --> ctx["<b>SHA256_CTX</b>, <b>SHA512_CTX</b><br/>buffer, length, hash value"]
    ctx --> block["block_data_order<br/>whole blocks"]
    ctx -- "at the end" --> pad["<b>padding</b><br/>0x80, zeros, length"]
    pad --> block
    block --> ctx
    ctx --> out["digest, cut to<br/>28, 32 or 48 bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class hasher,ctx,pad,block step
    class out done
```

Each hasher holds one context of the copied package, which has OpenSSL's structure: a buffer for the bytes after the
last whole block, the length, and the hash value. SHA-224 shares SHA-256's context, and SHA-384, SHA-512/224 and
SHA-512/256 share SHA-512's, with another initial value and the digest cut short. The compression functions compute
the 64 or 80 words of the schedule first and then the rounds, in plain scalar code.

The crate picks a backend when it runs: the SHA instructions for SHA-256 if the processor has them, AVX2 for SHA-512,
or portable code. Rattle's library has no SHA instructions, so a proved path with them can't be written yet. The AVX2
path for SHA-512 could be, with Rattle's `Simd`, and isn't done.

## API

| Part | Available |
|:--|:--|
| `Digest` | `new`, `new_with_prefix`, `update`, `chain_update`, `finalize`, `finalize_into`, `finalize_reset`, `finalize_into_reset`, `reset`, `output_size`, `digest` |
| `Sha224`, `Sha256`, `Sha384`, `Sha512`, `Sha512_224`, `Sha512_256` | `Digest`, `Default`, `Clone`, `Debug` |
| `block_api` | `compress256`, `compress512` |
| Not in the Rust crate | `Digest::update_bytes`, which takes a `&[u8]` only |

As in the crate, the methods come from the trait, so your code has to `use sha2::Digest`.

### What is missing

- Backends with SHA-NI, AVX2 and the instructions of other processors.
- The other traits of the crate `digest`: `DynDigest`, `FixedOutput`, `Update`, `Reset`, the one for HMAC, and the
  object identifiers.
- `Sha256VarCore`, `Sha512VarCore` and the other types of `block_api`, `SerializableState`, the feature `zeroize`,
  and a `no_std` build.

### What differs

- A digest is a `[u8; N]`. In the crate it is an `Array` of the crate `hybrid-array`. Code that uses `&digest[..]`
  works with both.
- `Digest` is a trait of this library, so another library's hash function can't be put in its place.

## Use it with an AI model

[`skills/sha2-rattle`](skills/sha2-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/sha2-rattle
/plugin install sha2-rattle@sha2-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/sha2-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that hashes a file header and its chunks with SHA-256, and prove that the result is the digest of
> their concatenation.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`sha2/src`](sha2/src) | The crate's interface, with its contracts |
| [`sha2/specs`](sha2/specs) | What a hasher is after a message |
| [`sha2/proofs`](sha2/proofs) | The proofs of the interface |
| [`sha256`](sha256), [`sha512`](sha512) | SHA-256 and SHA-512 with their definitions and proofs, copied from openssl-rattle |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, and checks published digests |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 19,368 cases for the six hash functions, and compares each with what the Rust crate
0.11.3 gives. A quarter of them hash a message at once, in three ways, with the `Debug` text and `output_size`. A
quarter hash it three times by the same hasher, in up to eight random pieces, with copies of the hasher that go on in
another way, and `finalize_reset`, `finalize_into_reset` and `reset`. A quarter use pieces of one length from 1 to 300
bytes, and a quarter use `compress256` or `compress512` from a random state. The lengths are all from 0 to 600, some
around 64 KiB and 1 MiB, 3,000,001 and 200 random ones. The bytes are random, all 0, all 255, all high or counting up.

The same program checks 28 published digests: the SHA-2 tests of OpenSSL's `evpmd_sha.txt`, which are NIST's examples
for FIPS 180-4, a million letters `a` for four of the hashes, and vectors of NIST's SHS CAVP for SHA-512/224 and
SHA-512/256; and the 16 MiB tests of the Rust crate for SHA-256 and SHA-512.

<details>
<summary><b>Twelve planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and
each left a goal open:

- `new` of `Sha256` starts at the initial value of SHA-224
- `update` of `Sha512` drops the second half of each piece
- `finalize` of `Sha384` keeps the last 48 bytes of SHA-512's result and not the first
- `finalize_reset` of `Sha256` doesn't reset
- `reset` of `Sha224` does nothing
- `output_size` of `Sha512_256` says 28
- `digest` hashes the message twice
- `compress256` skips the last block
- `compress512` skips the first block
- `new` of `Sha512_224` starts at the initial value of SHA-512/256
- the last round constant of the copied SHA-256 is wrong
- the copied `SHA512_Final` pads with the byte 0x01 and not 0x80

</details>

## Benchmarks

The lower the better. `Rust` is `sha2` 0.11.3, built by rustc 1.97 with LTO, and the last column has AVX2 for the
whole program. The crate chooses its backend when it runs: on this machine, which has no SHA instructions, that is its
portable code for SHA-256 and its AVX2 code for SHA-512.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| SHA-256 of 64 bytes | 0.65 µs | 0.81 µs | 0.81 µs |
| SHA-256 of 1 KiB | 5.35 µs | 6.59 µs | 6.58 µs |
| SHA-256 of 1 MiB | 5.16 ms | 6.29 ms | 6.31 ms |
| SHA-512 of 64 bytes | 0.42 µs | 0.39 µs | 0.44 µs |
| SHA-512 of 1 KiB | 3.58 µs | 2.92 µs | 3.35 µs |
| SHA-512 of 1 MiB | 3.20 ms | 2.58 ms | 2.94 ms |

**SHA-256 takes 0.8 times as long as the crate's portable code, and SHA-512 1.25 times as long as its AVX2 code.**
On a processor with SHA-NI the crate's SHA-256 is several times faster, and this library isn't. These are the best of
3 runs, on a shared cloud machine (Intel Xeon at 2.2 GHz) that was busy with other work; an earlier set of runs, on the
machine when it was busier, had both hashes slower than the crate, so small differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should I use it instead of the crate?

Only if you want the proofs. The crate is faster with SHA-NI and for SHA-512, has been used for years, and has
backends for many processors.

### Is SHA-2 secure?

No practical collision or preimage of SHA-256 or SHA-512 is known. The proofs say that the code computes the standard,
not that the standard is secure. For a message with a key, use HMAC, not a plain digest of the key and the message,
which lets others extend the message.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `sha2` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `sha2/src` and the definitions in `sha256/specs` and `sha512/specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //sha2:sha2.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/sha2-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

sha2-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The packages `sha256` and `sha512` come from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle), whose
structure follows OpenSSL's, under the Apache License 2.0. The interface follows the Rust crates `sha2` and `digest`
of the RustCrypto developers, under MIT or Apache-2.0. [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
