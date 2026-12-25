# 2026-05-04 — Initial Rust port

## Symptom
Elixir `passphrase` ships as a BEAM escript and won't produce a single static binary
for Windows/macOS/Linux without dragging the runtime along.

## Root cause
Wrong tool for the deployment shape. The generator itself is ~150 lines; the rest is
the embedded word list.

## Fix
Reimplemented in Rust. Choices worth remembering:
- `age` (scrypt recipient) instead of a hand-rolled ChaCha20-Poly1305 + Argon2
  container — gives us a documented file format, ASCII armor, and an audited KDF.
- `include_bytes!("../wordlist.txt")` baked the 32k-word list into the binary as
  a `&'static str`. Decompression is `Wordlist::from_text` at startup; no I/O.
- Wordlist source autodetect: first 21 bytes (`age-encryption.org/v1`) or the
  ASCII-armor header decide whether to invoke `age::Decryptor`.
- `OsRng` directly into `SliceRandom::choose` and `Rng::gen_range`. No PRNG seed
  state lives in the binary.

## Design decisions (made)
- **Digit placement**: uniform across all `length + 1` slots
  (`rng.gen_range(0..=length)`). Diverges from Elixir, which excluded
  position 0; gains log2(length+1) bits of entropy.
- **Passphrase resolution**: strict priority `--passphrase-file` >
  `--passphrase-env` > `--prompt-passphrase`. No "exactly one source"
  error — first source wins, others ignored. `Ok(None)` only when no
  source is set; the wordlist loader raises the user-facing
  "encrypted file needs a passphrase" error in that case.

## Follow-up
- Cross-compile CI matrix (Linux/macOS/Windows) not yet wired up.
- Consider re-encrypting the embedded `wordlist.txt` and shipping only
  the ciphertext in-source for a "secret-by-default" build.
