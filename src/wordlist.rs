use anyhow::{Context, Result, bail};
use std::path::Path;

use crate::crypto;

const EMBEDDED_WORDLIST: &str = include_str!("../wordlist.txt");

#[derive(Debug, Clone)]
pub struct Wordlist {
    words: Vec<String>,
}

impl Wordlist {
    pub fn embedded() -> Self {
        Self::from_text(EMBEDDED_WORDLIST)
    }

    pub fn from_text(text: &str) -> Self {
        let words = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_owned)
            .collect();
        Self { words }
    }

    pub fn from_path(path: &Path, passphrase: Option<&str>) -> Result<Self> {
        let bytes =
            std::fs::read(path).with_context(|| format!("reading wordlist {}", path.display()))?;
        let text = if crypto::looks_encrypted(&bytes) {
            let passphrase = passphrase.ok_or_else(|| {
                anyhow::anyhow!(
                    "wordlist {} is encrypted; supply a passphrase",
                    path.display()
                )
            })?;
            crypto::decrypt(&bytes, passphrase)
                .with_context(|| format!("decrypting wordlist {}", path.display()))?
        } else {
            String::from_utf8(bytes)
                .with_context(|| format!("wordlist {} is not valid UTF-8", path.display()))?
        };
        let list = Self::from_text(&text);
        if list.words.is_empty() {
            bail!("wordlist {} contained no usable words", path.display());
        }
        Ok(list)
    }

    pub fn words(&self) -> &[String] {
        &self.words
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_wordlist_loads_thousands_of_words() {
        let list = Wordlist::embedded();
        assert!(
            list.len() > 1000,
            "embedded wordlist should have many words, got {}",
            list.len()
        );
    }

    #[test]
    fn embedded_wordlist_is_unique_lowercase_and_3_to_12_letters() {
        let list = Wordlist::embedded();
        let mut seen = std::collections::HashSet::new();
        for word in list.words() {
            assert!(
                (3..=12).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_lowercase()),
                "unexpected word {word:?}"
            );
            assert!(seen.insert(word), "duplicate word {word:?}");
        }
        // The README's entropy figures assume at least 15 bits per word.
        assert!(seen.len() >= 1 << 15, "only {} words", seen.len());
    }

    #[test]
    fn embedded_wordlist_has_no_blocked_words() {
        let blocked = Wordlist::from_text(include_str!("../scripts/wordlist/blocklist.txt"));
        assert!(!blocked.is_empty());
        let blocked: std::collections::HashSet<_> = blocked.words().iter().collect();
        let list = Wordlist::embedded();
        let found: Vec<_> = list
            .words()
            .iter()
            .filter(|w| blocked.contains(w))
            .collect();
        assert!(found.is_empty(), "blocked words present: {found:?}");
    }

    #[test]
    fn from_text_strips_blanks_and_comments() {
        let list = Wordlist::from_text("alpha\n\n# comment\nbeta\n  gamma  \n");
        assert_eq!(list.words(), &["alpha", "beta", "gamma"]);
    }

    #[test]
    fn from_path_reads_plaintext() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("words.txt");
        std::fs::write(&path, "one\ntwo\nthree\n").unwrap();
        let list = Wordlist::from_path(&path, None).unwrap();
        assert_eq!(list.words(), &["one", "two", "three"]);
    }

    #[test]
    fn from_path_decrypts_age_file_with_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("words.age");
        let encrypted = crypto::encrypt("alpha\nbeta\n", "hunter2").unwrap();
        std::fs::write(&path, &encrypted).unwrap();

        let list = Wordlist::from_path(&path, Some("hunter2")).unwrap();
        assert_eq!(list.words(), &["alpha", "beta"]);
    }

    #[test]
    fn from_path_errors_on_missing_passphrase_for_encrypted_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("words.age");
        let encrypted = crypto::encrypt("alpha\n", "hunter2").unwrap();
        std::fs::write(&path, &encrypted).unwrap();

        let err = Wordlist::from_path(&path, None).unwrap_err();
        assert!(
            err.to_string().contains("encrypted"),
            "unexpected error: {err}"
        );
    }
}
