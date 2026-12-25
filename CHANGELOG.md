# Changelog

All notable changes to this project will be documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.1] - 2026-12-25

### Changed
- The README covers installing from crates.io and links to the website.
- Release builds for macOS now run on Intel runners, and the release workflow can be run manually as a dry run. The program itself is unchanged.

## [0.5.0] - 2026-12-25

### Added
- `scripts/wordlist/build_wordlist.py` generates the embedded wordlist from a pinned, checksummed SCOWL release.
- SCOWL copyright and permission notices in `LICENSES/SCOWL.txt`, also included in release archives.

### Changed
- The embedded wordlist is now derived from SCOWL: 37,515 words of 3 to 12 letters, with crude words removed. Default passphrases have about 87.8 bits of entropy, up from 86.7.
- The package is now named `passphrase-cli`. The command and library are still named `passphrase`.

## [0.4.0] - 2026-12-24

### Added
- `--separator-chars <CHARS>` sets the characters `--separator random` chooses from. It is an error to use it with any other separator, or to pass an empty set, letters, digits, or control characters. Duplicates are ignored.

### Changed
- Library: `Separator::Random` now carries its character set, so `Separator` is no longer `Copy`. Use `Separator::random_from` to build a custom set.

## [0.3.0] - 2026-05-04

### Changed
- Digits are now placed in word-adjacent slots (one of two per word: immediately before or immediately after the word), so a digit is never separated from its word by the separator. The previous "digit at position 0" outputs of the form `7-word-...` are gone.
- Number of digits per passphrase scales with length: `ceil(length / 4)`. Lengths 1–4 get 1 digit, 5–8 get 2, 9–12 get 3, etc. Slots are sampled without replacement from the `2 * length` available slots.

## [0.2.0] - 2026-05-04

### Added
- `scripts/install.sh` for Linux/macOS and `scripts/install.ps1` for Windows. Each script ensures a Rust toolchain is available (installing rustup if missing), builds the project in release mode, and installs the binary into a per-user PATH directory.

## [0.1.0] - 2026-05-04

### Added
- Initial Rust port of the Elixir passphrase generator.
- `passphrase` CLI: `--count`, `--length`, `--separator`, `--wordlist`.
- `passphrase encrypt-wordlist <in> <out>` subcommand using `age` (scrypt + ChaCha20-Poly1305).
- Embedded wordlist (32k words) baked in via `include_bytes!`.
- Plaintext, file-based, and embedded wordlist sources, with autodetection of `age` ciphertext.
- Digit placement is uniform across all `length + 1` slots (adds log2(length+1) bits over the Elixir behaviour).
- Passphrase sources resolve in priority order: `--passphrase-file` > `--passphrase-env` > `--prompt-passphrase`. No source is required for plaintext wordlists; an encrypted wordlist with no source yields a clear error.
