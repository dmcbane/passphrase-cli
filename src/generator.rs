use anyhow::{Result, bail};
use rand::Rng;
use rand::seq::{IteratorRandom, SliceRandom};

use crate::wordlist::Wordlist;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Separator {
    Dash,
    Dot,
    Underline,
    Asterisk,
    Equals,
    /// Picks uniformly from these characters. Must be non-empty; build custom
    /// sets with [`Separator::random_from`], which validates them.
    Random(Vec<char>),
}

impl Separator {
    const DEFAULT_RANDOM: &'static [char] = &['-', '.', '_', '*', '='];

    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "dash" => Self::Dash,
            "dot" => Self::Dot,
            "underline" => Self::Underline,
            "asterisk" => Self::Asterisk,
            "equals" => Self::Equals,
            "random" => Self::Random(Self::DEFAULT_RANDOM.to_vec()),
            other => bail!("unknown separator: {other}"),
        })
    }

    /// A random separator that chooses among `chars`. Duplicates are ignored so
    /// that every distinct character is equally likely.
    pub fn random_from(chars: &str) -> Result<Self> {
        let mut set = Vec::new();
        for c in chars.chars() {
            if c.is_alphanumeric() || c.is_control() {
                bail!(
                    "invalid separator character {c:?}: letters, digits, and control characters are not allowed"
                );
            }
            if !set.contains(&c) {
                set.push(c);
            }
        }
        if set.is_empty() {
            bail!("separator characters must include at least one character");
        }
        Ok(Self::Random(set))
    }

    fn pick<R: Rng + ?Sized>(&self, rng: &mut R) -> char {
        match self {
            Self::Dash => '-',
            Self::Dot => '.',
            Self::Underline => '_',
            Self::Asterisk => '*',
            Self::Equals => '=',
            Self::Random(set) => *set.choose(rng).expect("random separator set is non-empty"),
        }
    }
}

pub struct GenerateOpts<'a> {
    pub wordlist: &'a Wordlist,
    pub length: usize,
    pub separator: Separator,
}

pub fn generate<R: Rng + ?Sized>(rng: &mut R, opts: GenerateOpts<'_>) -> Result<String> {
    if opts.length == 0 {
        bail!("length must be >= 1");
    }
    if opts.wordlist.is_empty() {
        bail!("wordlist is empty");
    }

    let words: Vec<String> = (0..opts.length)
        .map(|_| {
            let w = opts
                .wordlist
                .words()
                .choose(rng)
                .expect("wordlist non-empty");
            capitalize(w)
        })
        .collect();

    // Two slots per word — index `2*i` is "before word i", `2*i + 1` is
    // "after word i". A digit always sits in one of these slots so it is
    // glued directly to a word with no separator between them.
    let total_slots = 2 * opts.length;
    let num_digits = digit_count(opts.length);
    let chosen_slots: Vec<usize> = (0..total_slots).choose_multiple(rng, num_digits);

    let mut pre = vec![None::<char>; opts.length];
    let mut post = vec![None::<char>; opts.length];
    for slot in chosen_slots {
        let word_idx = slot / 2;
        let digit = char::from_digit(rng.gen_range(1..=9), 10).expect("1..=9 is a valid digit");
        if slot % 2 == 0 {
            pre[word_idx] = Some(digit);
        } else {
            post[word_idx] = Some(digit);
        }
    }

    let mut out = String::new();
    for i in 0..opts.length {
        if i > 0 {
            out.push(opts.separator.pick(rng));
        }
        if let Some(c) = pre[i] {
            out.push(c);
        }
        out.push_str(&words[i]);
        if let Some(c) = post[i] {
            out.push(c);
        }
    }
    Ok(out)
}

/// One digit per (partial) group of four words: ceil(length / 4).
fn digit_count(length: usize) -> usize {
    length.div_ceil(4)
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c
            .to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn fixture() -> Wordlist {
        Wordlist::from_text("alpha\nbeta\ngamma\ndelta\nepsilon\n")
    }

    #[test]
    fn separator_parse_round_trip() {
        assert_eq!(Separator::parse("dash").unwrap(), Separator::Dash);
        assert_eq!(
            Separator::parse("random").unwrap(),
            Separator::Random(vec!['-', '.', '_', '*', '='])
        );
        assert!(Separator::parse("nope").is_err());
    }

    #[test]
    fn random_from_dedupes_characters() {
        assert_eq!(
            Separator::random_from("-+-·+").unwrap(),
            Separator::Random(vec!['-', '+', '·'])
        );
    }

    #[test]
    fn random_from_rejects_unusable_sets() {
        for (chars, expected) in [
            ("", "at least one"),
            ("-a", "'a'"),
            ("7-", "'7'"),
            ("-\n", "'\\n'"),
        ] {
            let err = Separator::random_from(chars).unwrap_err().to_string();
            assert!(err.contains(expected), "{chars:?} gave {err:?}");
        }
    }

    #[test]
    fn random_from_uses_all_and_only_the_given_characters() {
        let wl = fixture();
        let mut rng = StdRng::seed_from_u64(1);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..200 {
            let phrase = generate(
                &mut rng,
                GenerateOpts {
                    wordlist: &wl,
                    length: 5,
                    separator: Separator::random_from("+~·").unwrap(),
                },
            )
            .unwrap();
            seen.extend(phrase.chars().filter(|c| !c.is_ascii_alphanumeric()));
        }
        assert_eq!(seen.into_iter().collect::<String>(), "+~·");
    }

    #[test]
    fn generates_passphrase_with_expected_shape() {
        let mut rng = StdRng::seed_from_u64(42);
        let wl = fixture();
        let phrase = generate(
            &mut rng,
            GenerateOpts {
                wordlist: &wl,
                length: 4,
                separator: Separator::Dash,
            },
        )
        .unwrap();

        let digit_count = phrase.chars().filter(|c| c.is_ascii_digit()).count();
        assert_eq!(digit_count, 1, "expected exactly one digit in {phrase:?}");

        let alpha_runs: Vec<&str> = phrase
            .split(|c: char| !c.is_alphabetic())
            .filter(|s| !s.is_empty())
            .collect();
        assert_eq!(alpha_runs.len(), 4, "expected 4 word runs in {phrase:?}");
        for w in &alpha_runs {
            let first = w.chars().next().unwrap();
            assert!(first.is_uppercase(), "word {w:?} should be capitalized");
        }
    }

    /// Every digit must be glued directly to a word — no separator between a
    /// digit and the word it attaches to. Equivalently: at least one of a
    /// digit's immediate neighbours is alphabetic. Run many seeds because
    /// the bug is positional and easy to miss with a single sample.
    #[test]
    fn digits_are_always_attached_to_a_word() {
        let wl = fixture();
        for seed in 0u64..200 {
            for length in 1..=12 {
                let mut rng = StdRng::seed_from_u64(seed);
                let phrase = generate(
                    &mut rng,
                    GenerateOpts {
                        wordlist: &wl,
                        length,
                        separator: Separator::Dash,
                    },
                )
                .unwrap();
                let bytes = phrase.as_bytes();
                for (i, &b) in bytes.iter().enumerate() {
                    if !b.is_ascii_digit() {
                        continue;
                    }
                    let left_ok = i > 0 && (bytes[i - 1] as char).is_ascii_alphabetic();
                    let right_ok =
                        i + 1 < bytes.len() && (bytes[i + 1] as char).is_ascii_alphabetic();
                    assert!(
                        left_ok || right_ok,
                        "digit at byte {i} of {phrase:?} (length={length}, seed={seed}) is not adjacent to a word",
                    );
                }
                // Sanity: never starts or ends with the separator itself.
                assert_ne!(
                    bytes.first(),
                    Some(&b'-'),
                    "leading separator in {phrase:?}"
                );
                assert_ne!(
                    bytes.last(),
                    Some(&b'-'),
                    "trailing separator in {phrase:?}"
                );
            }
        }
    }

    /// One digit per group of (up to) four words: ceil(length / 4).
    #[test]
    fn digit_count_is_ceil_length_over_four() {
        let wl = fixture();
        let cases = [
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 1),
            (5, 2),
            (6, 2),
            (7, 2),
            (8, 2),
            (9, 3),
            (12, 3),
            (13, 4),
        ];
        for (length, expected) in cases {
            let mut rng = StdRng::seed_from_u64(length as u64);
            let phrase = generate(
                &mut rng,
                GenerateOpts {
                    wordlist: &wl,
                    length,
                    separator: Separator::Dash,
                },
            )
            .unwrap();
            let digits = phrase.chars().filter(|c| c.is_ascii_digit()).count();
            assert_eq!(
                digits, expected,
                "length={length}: expected {expected} digit(s), got {digits} in {phrase:?}",
            );
        }
    }

    #[test]
    fn rejects_zero_length() {
        let mut rng = StdRng::seed_from_u64(0);
        let wl = fixture();
        let err = generate(
            &mut rng,
            GenerateOpts {
                wordlist: &wl,
                length: 0,
                separator: Separator::Dash,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("length"));
    }
}
