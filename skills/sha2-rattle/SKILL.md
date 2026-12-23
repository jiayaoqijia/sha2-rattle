---
name: sha2-rattle
description: "Use sha2-rattle, SHA-224, SHA-256, SHA-384, SHA-512, SHA-512/224 and SHA-512/256 (the crate sha2 0.11.3) with proofs, for Rattle. Use when Rattle code (.rt files) uses `sha2::Sha256`, `sha2::Sha512` or `sha2::Digest`, needs a SHA-2 digest of a file, a message or a protocol field, when porting Rust code that uses the `sha2` crate, or when a proof has to say what such a digest is."
license: GPL-3.0-only
---

# sha2-rattle

SHA-2 with the interface of the Rust crate `sha2` 0.11.3. Its contracts are proved from FIPS 180-4, so your proofs
can build on them. The proofs say that the code computes the standard's digests however the message is cut. They say
nothing about security or timing, and the library has no path with SHA-NI or AVX2, so the crate is faster with
SHA-NI and for SHA-512.

Before you use it, ask what the digest is for:

- For a message with a key, such as an authentication tag: use HMAC, not a digest of the key and the message, which
  lets others extend the message.
- For passwords: use a function made for them, such as Argon2 or scrypt.
- For checksums, content addresses, signatures over a digest and protocols that name SHA-2: use this library.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `sha2-rattle`. If there is none, clone `https://github.com/jiayaoqijia/sha2-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "sha2_rattle")
   local_path_override(module_name = "sha2_rattle", path = "../sha2-rattle")
   ```

3. Add `"@sha2_rattle//sha2"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use sha2::{Digest, Sha256, Sha384, Sha512};

let at_once: [u8; 32] = Sha256::digest(b"abc");

let mut hasher = Sha256::new();  // or Sha256::new_with_prefix("a")
hasher.update("a");              // &str, &[u8], arrays, Vec<u8>, String and references to them
hasher.update(b"bc");
let copy = hasher.clone();       // goes on by itself
let digest = hasher.finalize();  // finalize_reset keeps the hasher for the next message
assert!(digest == at_once && copy.chain_update("d").finalize() != digest);

let long: [u8; 64] = Sha512::digest(b"abc");
let mid: [u8; 48] = Sha384::digest(b"abc");
```

- **`use sha2::Digest` is needed.** All methods come from that trait, as in the crate.
- **How the message is cut doesn't matter**, only its bytes.
- A digest is a `[u8; N]` (28, 32, 48 or 64), and not an `Array` as in the crate.
- `update` takes a value or a reference. A `Vec` that is still needed has to go in as `&vec`.
- `block_api::compress256(&mut state, &blocks)` and `compress512` run the compression function alone.
- `DynDigest`, `zeroize`, saving a hasher's state, and the SHA instructions of the processor are missing.

## Prove with it

A contract sees a hasher by the message that it has got. `Rattle.sha2.specs` has the words:

| Word | Meaning |
|:--|:--|
| `after256 iv message`, `after512 iv message` | The hasher after these bytes, in whatever pieces they came |
| `iv224`, `iv256`, `iv384`, `iv512`, `iv512_224`, `iv512_256` | The initial values, which tell the hashers apart |
| `sha224`, `sha256`, `sha384`, `sha512`, `sha512_224`, `sha512_256` | The digests of the standard, as lists of bytes |
| `compress_all256`, `compress_all512` | The hash value after a list of blocks, for `block_api` |

The steps of the standard are in `Rattle.sha256.specs.Fips` and `Rattle.sha512.specs.Fips`.

| After | The fact is |
|:--|:--|
| `Sha256::new()`, `Sha256::default()`, `hasher.reset()` | The hasher is `after256 iv256 []` |
| `hasher.update(bytes)` | If it was `after256 iv256 message`, it is `after256 iv256 (message ++ bytes.now)` |
| `hasher.finalize()` | If it was `after256 iv256 message`, `result ≡ sha256 message` |
| `Sha256::digest(bytes)` | `result ≡ sha256 bytes.now` |

The others are alike: `Sha224` uses `after256 iv224` and `sha224`, `Sha512_256` uses `after512 iv512_256` and
`sha512_256`. So a function that hashes some pieces has a contract such as this one:

```rattle
ghost { from Rattle.sha2.specs use sha256 };

#[total]
pub fn checksum(header: &[u8], body: &[u8]) -> [u8; 32]
    ensures { result ≡ sha256 (header.now ++ body.now) }
{
    let mut hasher = Sha256::new();
    hasher.update(header);
    hasher.update(body);
    hasher.finalize()
}
```

The standard library's own tactic proves it. With three pieces or more, add `append_assoc` to the rule set, as
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) does:

```antt
from Rattle.core.specs.Lemmas.Auto use auto
from std.List use append_assoc

pub ruleset default_tactic = (auto, append_assoc)
```

For a loop that hashes many pieces, let the invariant say `hasher ≡ after256 iv256` of the bytes so far.

Nothing here gives `a ≡ b` from `sha256 a ≡ sha256 b`. That is collision resistance, which no proof covers. A
contract that needs it has to name the messages and not their digests.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program
that contains the library can then not be distributed.
