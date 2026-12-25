# passphrase-cli

Cross-platform passphrase generator with optional encrypted wordlists.

Website: <https://dmcbane.github.io/passphrase-cli/>

`passphrase` produces several diceware-style passphrases at once: a sequence of
random words from a wordlist, joined by a separator, with random digits glued
directly to words (never separated from their word by the separator). The
default wordlist (37,515 words) is embedded in the binary; you can also supply
your own plaintext wordlist or an
[`age`](https://age-encryption.org)-encrypted one.

```
$ passphrase
1Parrot-Spruce-Anvil-Rumor7-Glade
Viola-Quill-3Bramble-Minnow-Thaw9
Truck8-Ostrich-Box-4Cloud-Deterministic
...
```

Each word has two possible digit slots — immediately before or immediately
after it — so the shape is `#word#-#word#-...-#word#` where `#` is a slot that
may hold a digit. The number of digits per passphrase is
`ceil(length / 4)`: lengths 1–4 get 1 digit, 5–8 get 2, 9–12 get 3, and so on.
Slots are sampled without replacement from the `2 * length` available slots.

## Install

### Linux / macOS

From a clone of the repo:

```sh
./scripts/install.sh
```

This will:

1. Install rustup (stable toolchain) via the official installer if `cargo` is
   not already on your PATH.
2. Build `passphrase` in release mode.
3. Install the binary to `$HOME/.local/bin/passphrase`.

Override the install location with `PREFIX` (binary goes to `$PREFIX/bin`):

```sh
PREFIX=/usr/local sudo -E ./scripts/install.sh
```

### Windows

From a clone of the repo, in PowerShell:

```powershell
.\scripts\install.ps1
```

This will:

1. Install rustup (stable toolchain) via `rustup-init.exe` if `cargo` is not
   already on your PATH.
2. Build `passphrase` in release mode.
3. Install `passphrase.exe` to `%LOCALAPPDATA%\Programs\passphrase` and add
   that directory to your user PATH.

Override the install directory or skip the PATH update:

```powershell
.\scripts\install.ps1 -InstallDir 'C:\tools\passphrase' -SkipPathUpdate
```

If script execution is blocked, run it as:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1
```

### From source with cargo

Without cloning (the package is `passphrase-cli`; the command is `passphrase`):

```sh
cargo install --locked --git https://github.com/dmcbane/passphrase-cli
```

Or from a clone:

```sh
cargo install --path . --locked
```

## Usage

```
passphrase [OPTIONS] [COMMAND]
```

Common options:

| Flag | Description | Default |
| --- | --- | --- |
| `-c`, `--count <N>` | number of passphrases to generate | `4` |
| `-l`, `--length <N>` | words per passphrase | `5` |
| `-s`, `--separator <NAME>` | `dash`, `dot`, `underline`, `asterisk`, `equals`, or `random` | `dash` |
| `--separator-chars <CHARS>` | characters `--separator random` may choose from (no letters, digits, or control characters) | `-._*=` |
| `-w`, `--wordlist <PATH>` | plaintext or `.age` wordlist (otherwise embedded list is used) | — |

To choose which characters the random separator draws from (quote them so the
shell doesn't interpret them):

```sh
passphrase --separator random --separator-chars '-+~'
```

With `k = ceil(length / 4)` digits, each from 1 to 9, placed in `k` of the
`2 * length` slots, the digits add `log2(C(2 * length, k) * 9^k)` bits of
entropy on top of the per-word entropy: about 11.8 bits at the default length
of 5.

### Entropy

Each word from the embedded list adds `log2(37515)`, about 15.2 bits. Totals
include the digits; a random separator adds a little more.

| Words (`--length`) | Total entropy |
| --- | --- |
| 4 | 67.0 bits |
| 5 (default) | 87.8 bits |
| 6 | 103.6 bits |
| 7 | 119.2 bits |
| 8 | 134.8 bits |

These figures assume an attacker knows the wordlist and the settings. For more
strength, add words: one more word is worth more than 15 bits, while doubling
the wordlist adds only 1 bit per word.

### Encrypted wordlists

Encrypt a plaintext wordlist (one word per line; `#` comments and blanks are
ignored):

```sh
passphrase encrypt-wordlist words.txt words.age --prompt-passphrase
```

Use it:

```sh
passphrase --wordlist words.age --prompt-passphrase
```

Passphrase sources are tried in priority order:
`--passphrase-file` > `--passphrase-env <VAR>` > `--prompt-passphrase`. For
non-interactive use, point `--passphrase-file` at a file whose first line is
the passphrase, or set an env var and pass `--passphrase-env`.

Wordlist files are autodetected: anything starting with the `age` armor header
is decrypted, otherwise it's read as plaintext UTF-8.

## Embedded wordlist

`wordlist.txt` is generated from
[SCOWL](http://wordlist.aspell.net/) (Spell Checker Oriented Word Lists)
2020.12.07 by Kevin Atkinson and others. It contains the American English words
up to level 35 that have 3 to 12 letters and no capitals, accents, or
punctuation, minus the crude words in `scripts/wordlist/blocklist.txt`.

To regenerate it (Python 3, standard library only):

```sh
python3 scripts/wordlist/build_wordlist.py
```

The script downloads that SCOWL release and checks its SHA-256. Level, lengths,
and categories are constants at the top.

## License

The code is MIT; see [LICENSE](LICENSE). The embedded wordlist is derived from
SCOWL, Copyright 2000-2018 by Kevin Atkinson, and is distributed under SCOWL's
permissive terms; see [LICENSES/SCOWL.txt](LICENSES/SCOWL.txt) for the full
copyright and permission notices, which must accompany redistributed copies.
