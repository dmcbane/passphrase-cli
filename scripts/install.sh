#!/usr/bin/env sh
# Install the `passphrase` binary on Linux or macOS.
#
# - Ensures a Rust toolchain (cargo) is available, installing rustup if needed.
# - Builds the project in release mode from the repository root.
# - Installs the resulting binary to a directory on the user's PATH.
#
# Honors:
#   PREFIX       install into "$PREFIX/bin" (default: $HOME/.local)
#   NO_MODIFY_PATH  if set, skip rustup's PATH modification when installing rustup

set -eu

BIN_NAME="passphrase"

log() { printf '==> %s\n' "$*"; }
warn() { printf 'warning: %s\n' "$*" >&2; }
err() { printf 'error: %s\n' "$*" >&2; exit 1; }

# Resolve repository root (parent of this script's directory).
script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo_root=$(CDPATH= cd -- "$script_dir/.." && pwd)

case "$(uname -s)" in
    Linux|Darwin) : ;;
    *) err "this installer supports Linux and macOS only; use install.ps1 on Windows" ;;
esac

# Ensure a Rust toolchain is available.
if ! command -v cargo >/dev/null 2>&1; then
    # rustup may be installed but its shims not on PATH yet.
    if [ -f "$HOME/.cargo/env" ]; then
        # shellcheck disable=SC1091
        . "$HOME/.cargo/env"
    fi
fi

if ! command -v cargo >/dev/null 2>&1; then
    log "cargo not found; installing rustup (stable toolchain)"
    if ! command -v curl >/dev/null 2>&1; then
        err "curl is required to install rustup; please install curl and re-run"
    fi
    rustup_args="-y --default-toolchain stable --profile minimal"
    if [ "${NO_MODIFY_PATH:-}" != "" ]; then
        rustup_args="$rustup_args --no-modify-path"
    fi
    # shellcheck disable=SC2086
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- $rustup_args
    if [ -f "$HOME/.cargo/env" ]; then
        # shellcheck disable=SC1091
        . "$HOME/.cargo/env"
    fi
fi

command -v cargo >/dev/null 2>&1 || err "cargo still not on PATH after install attempt"

log "building $BIN_NAME in release mode"
( cd "$repo_root" && cargo build --release --locked )

built_bin="$repo_root/target/release/$BIN_NAME"
[ -x "$built_bin" ] || err "expected binary not found at $built_bin"

# Pick install destination.
prefix="${PREFIX:-$HOME/.local}"
install_dir="$prefix/bin"
mkdir -p "$install_dir"

dest="$install_dir/$BIN_NAME"
log "installing to $dest"
# install(1) handles permissions and atomic replace on both Linux and macOS.
install -m 0755 "$built_bin" "$dest"

# PATH check.
case ":${PATH:-}:" in
    *":$install_dir:"*)
        log "done. '$BIN_NAME' is on your PATH."
        ;;
    *)
        warn "'$install_dir' is not on your PATH."
        warn "add it by appending the following to your shell profile (~/.bashrc, ~/.zshrc, etc.):"
        printf '    export PATH="%s:$PATH"\n' "$install_dir" >&2
        ;;
esac
