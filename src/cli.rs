use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use rand::rngs::OsRng;
use std::path::PathBuf;

use crate::crypto;
use crate::generator::{self, GenerateOpts, Separator};
use crate::wordlist::Wordlist;

#[derive(Parser, Debug)]
#[command(name = "passphrase", version, about = "Generate random passphrases")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Number of passphrases to generate.
    #[arg(short, long, default_value_t = 4)]
    pub count: usize,

    /// Length in words.
    #[arg(short, long, default_value_t = 5)]
    pub length: usize,

    /// Separator: dash, dot, underline, asterisk, equals, random.
    #[arg(short, long, default_value = "dash")]
    pub separator: String,

    /// Characters `--separator random` may choose from [default: -._*=].
    ///
    /// Requires `--separator random`. Letters, digits, and control characters
    /// are rejected; duplicates are ignored.
    #[arg(long, value_name = "CHARS", allow_hyphen_values = true)]
    pub separator_chars: Option<String>,

    /// Wordlist file (plaintext or .age). Falls back to embedded list if omitted.
    #[arg(short, long)]
    pub wordlist: Option<PathBuf>,

    /// Read passphrase for an encrypted wordlist from this env var.
    #[arg(long, value_name = "VAR")]
    pub passphrase_env: Option<String>,

    /// Read passphrase for an encrypted wordlist from this file (first line).
    #[arg(long, value_name = "PATH")]
    pub passphrase_file: Option<PathBuf>,

    /// Prompt for passphrase on the controlling TTY.
    #[arg(long)]
    pub prompt_passphrase: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Encrypt a plaintext wordlist into an age file.
    EncryptWordlist {
        /// Plaintext input (one word per line, blanks and `#` comments ignored).
        input: PathBuf,
        /// Encrypted output path.
        output: PathBuf,
        #[arg(long, value_name = "VAR")]
        passphrase_env: Option<String>,
        #[arg(long, value_name = "PATH")]
        passphrase_file: Option<PathBuf>,
        #[arg(long)]
        prompt_passphrase: bool,
    },
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Some(Command::EncryptWordlist {
            input,
            output,
            passphrase_env,
            passphrase_file,
            prompt_passphrase,
        }) => encrypt_wordlist(
            input,
            output,
            passphrase_env,
            passphrase_file,
            prompt_passphrase,
        ),
        None => generate_phrases(cli),
    }
}

fn generate_phrases(cli: Cli) -> Result<()> {
    let separator = resolve_separator(&cli.separator, cli.separator_chars.as_deref())?;
    let wordlist = match &cli.wordlist {
        Some(path) => {
            let pass = resolve_passphrase(
                cli.passphrase_env.as_deref(),
                cli.passphrase_file.as_deref(),
                cli.prompt_passphrase,
                "Wordlist passphrase: ",
            )?;
            Wordlist::from_path(path, pass.as_deref())?
        }
        None => Wordlist::embedded(),
    };

    let mut rng = OsRng;
    for _ in 0..cli.count {
        let phrase = generator::generate(
            &mut rng,
            GenerateOpts {
                wordlist: &wordlist,
                length: cli.length,
                separator: separator.clone(),
            },
        )?;
        println!("{phrase}");
    }
    Ok(())
}

fn resolve_separator(name: &str, chars: Option<&str>) -> Result<Separator> {
    let separator = Separator::parse(name)?;
    match (separator, chars) {
        (separator, None) => Ok(separator),
        (Separator::Random(_), Some(chars)) => Separator::random_from(chars),
        (_, Some(_)) => anyhow::bail!("--separator-chars requires --separator random"),
    }
}

fn encrypt_wordlist(
    input: std::path::PathBuf,
    output: std::path::PathBuf,
    passphrase_env: Option<String>,
    passphrase_file: Option<std::path::PathBuf>,
    prompt_passphrase: bool,
) -> Result<()> {
    let plaintext =
        std::fs::read_to_string(&input).with_context(|| format!("reading {}", input.display()))?;
    let pass = resolve_passphrase(
        passphrase_env.as_deref(),
        passphrase_file.as_deref(),
        prompt_passphrase,
        "New wordlist passphrase: ",
    )?
    .ok_or_else(|| anyhow::anyhow!("a passphrase source is required to encrypt"))?;
    let encrypted = crypto::encrypt(&plaintext, &pass)?;
    std::fs::write(&output, encrypted).with_context(|| format!("writing {}", output.display()))?;
    Ok(())
}

/// Resolve the wordlist passphrase, with priority `file > env > prompt`.
///
/// Returns `Ok(None)` only when no source was requested at all. The caller
/// (e.g. `Wordlist::from_path`) is responsible for raising the user-facing
/// "encrypted file needs a passphrase" error if `None` shows up where a key
/// was actually required.
fn resolve_passphrase(
    env: Option<&str>,
    file: Option<&std::path::Path>,
    prompt: bool,
    prompt_label: &str,
) -> Result<Option<String>> {
    if let Some(path) = file {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("reading passphrase file {}", path.display()))?;
        let pass = raw.lines().next().unwrap_or("").trim().to_owned();
        if pass.is_empty() {
            anyhow::bail!("passphrase file {} is empty", path.display());
        }
        return Ok(Some(pass));
    }
    if let Some(name) = env {
        let value =
            std::env::var(name).with_context(|| format!("reading passphrase env var ${name}"))?;
        if value.is_empty() {
            anyhow::bail!("passphrase env var ${name} is empty");
        }
        return Ok(Some(value));
    }
    if prompt {
        let pass =
            rpassword::prompt_password(prompt_label).context("reading passphrase from terminal")?;
        if pass.is_empty() {
            anyhow::bail!("empty passphrase entered");
        }
        return Ok(Some(pass));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    // CLI parsing is covered by the integration test in tests/cli.rs.
    // resolve_passphrase has its own tests once you've implemented it.
    #[test]
    fn smoke() {
        // Placeholder so this module is non-empty for cargo test discovery.
    }
}
