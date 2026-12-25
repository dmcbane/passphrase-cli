use age::secrecy::SecretString;
use anyhow::{Context, Result};
use std::io::{Read, Write};

const AGE_BINARY_MAGIC: &[u8] = b"age-encryption.org/v1";
const AGE_ARMOR_HEADER: &[u8] = b"-----BEGIN AGE ENCRYPTED FILE-----";

pub fn encrypt(plaintext: &str, passphrase: &str) -> Result<Vec<u8>> {
    let encryptor = age::Encryptor::with_user_passphrase(SecretString::from(passphrase.to_owned()));

    let mut output = Vec::new();
    let mut writer = encryptor
        .wrap_output(&mut output)
        .context("initializing age encryptor")?;
    writer
        .write_all(plaintext.as_bytes())
        .context("writing plaintext to age encryptor")?;
    writer.finish().context("finalizing age stream")?;
    Ok(output)
}

pub fn decrypt(ciphertext: &[u8], passphrase: &str) -> Result<String> {
    let decryptor = age::Decryptor::new(ciphertext).context("parsing age ciphertext header")?;

    let identity = age::scrypt::Identity::new(SecretString::from(passphrase.to_owned()));
    let mut reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .context("decrypting age payload (wrong passphrase?)")?;

    let mut decrypted = String::new();
    reader
        .read_to_string(&mut decrypted)
        .context("reading decrypted payload as UTF-8")?;
    Ok(decrypted)
}

pub fn looks_encrypted(bytes: &[u8]) -> bool {
    bytes.starts_with(AGE_BINARY_MAGIC) || bytes.starts_with(AGE_ARMOR_HEADER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_recovers_plaintext() {
        let plaintext = "alpha\nbeta\ngamma\n";
        let ciphertext = encrypt(plaintext, "correct horse").unwrap();
        assert!(looks_encrypted(&ciphertext));
        let recovered = decrypt(&ciphertext, "correct horse").unwrap();
        assert_eq!(recovered, plaintext);
    }

    #[test]
    fn wrong_passphrase_fails() {
        let ciphertext = encrypt("secret words", "right one").unwrap();
        let err = decrypt(&ciphertext, "wrong one").unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.to_lowercase().contains("decrypt") || msg.to_lowercase().contains("passphrase"),
            "unexpected error: {msg}"
        );
    }

    #[test]
    fn looks_encrypted_rejects_plain_text() {
        assert!(!looks_encrypted(b"alpha\nbeta\n"));
    }
}
