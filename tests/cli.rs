use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn embedded_wordlist_generates_requested_count() {
    let out = Command::cargo_bin("passphrase")
        .unwrap()
        .args(["--count", "3", "--length", "4", "--separator", "dash"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 3);
    for line in &lines {
        assert!(
            line.chars().any(|c| c.is_ascii_digit()),
            "expected a digit in {line:?}"
        );
    }
}

#[test]
fn encrypts_then_uses_encrypted_wordlist() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("words.txt");
    let encrypted = dir.path().join("words.age");
    std::fs::write(&plain, "alpha\nbeta\ngamma\ndelta\nepsilon\n").unwrap();

    Command::cargo_bin("passphrase")
        .unwrap()
        .env("PP_KEY", "hunter2")
        .args([
            "encrypt-wordlist",
            plain.to_str().unwrap(),
            encrypted.to_str().unwrap(),
            "--passphrase-env",
            "PP_KEY",
        ])
        .assert()
        .success();

    Command::cargo_bin("passphrase")
        .unwrap()
        .env("PP_KEY", "hunter2")
        .args([
            "--wordlist",
            encrypted.to_str().unwrap(),
            "--passphrase-env",
            "PP_KEY",
            "--count",
            "1",
            "--length",
            "3",
        ])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^\S+\n$").unwrap());
}

#[test]
fn rejects_unknown_separator() {
    Command::cargo_bin("passphrase")
        .unwrap()
        .args(["--separator", "comma"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("unknown separator"));
}

#[test]
fn separator_chars_limits_random_separator() {
    let dir = tempfile::tempdir().unwrap();
    let words = dir.path().join("words.txt");
    std::fs::write(&words, "alpha\nbeta\ngamma\n").unwrap();

    // The leading hyphen must be taken as a value, not parsed as a flag.
    Command::cargo_bin("passphrase")
        .unwrap()
        .args(["--separator", "random", "--separator-chars", "-+"])
        .args(["--count", "20", "--wordlist", words.to_str().unwrap()])
        .assert()
        .success()
        .stdout(
            predicate::str::is_match(r"\A([A-Za-z0-9]+([-+][A-Za-z0-9]+){4}\n){20}\z").unwrap(),
        );
}

#[test]
fn rejects_empty_separator_chars() {
    Command::cargo_bin("passphrase")
        .unwrap()
        .args(["--separator", "random", "--separator-chars", ""])
        .assert()
        .failure()
        .stderr(predicate::str::contains("at least one"));
}

#[test]
fn separator_chars_requires_random_separator() {
    for separator in [&[][..], &["--separator", "dash"][..]] {
        Command::cargo_bin("passphrase")
            .unwrap()
            .args(separator)
            .args(["--separator-chars", "+~"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("requires --separator random"));
    }
}
