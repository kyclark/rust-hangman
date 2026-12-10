use anyhow::Result;
use assert_cmd::Command;
use predicates::prelude::*;

const PRG: &str = "hangman";

fn hangman(args: &[&str], stdin: &str) -> Result<assert_cmd::assert::Assert> {
    Ok(Command::cargo_bin(PRG)?
        .args(args)
        .write_stdin(stdin)
        .assert())
}

// --------------------------------------------------
#[test]
fn wins() -> Result<()> {
    hangman(&["-w", "cat"], "c\nx\nA\nt\n")?.success().stdout(
        predicate::str::ends_with("You guessed \"cat\" in 4 turns.\n"),
    );
    Ok(())
}

// --------------------------------------------------
// 0.1.0 counted right guesses too, so 11 different letters could not be
// guessed with the default --max.
#[test]
fn only_wrong_guesses_count() -> Result<()> {
    hangman(&["-w", "abcdefghijk"], "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\n")?
        .success()
        .stdout(predicate::str::contains("in 11 turns"));
    Ok(())
}

// --------------------------------------------------
// 0.1.0 compared guesses with their case, and counted typos and repeats
#[test]
fn case_typos_and_repeats() -> Result<()> {
    hangman(
        &["-f", "tests/inputs/cat.txt", "-m", "1"],
        "C\nc\ncc\n1\n\nA\nT\n",
    )?
    .success()
    .stdout(predicate::str::contains("in 3 turns"));
    Ok(())
}

// --------------------------------------------------
// 0.1.0 counted bytes: "café" had 5 blanks and "é" was 2 characters
#[test]
fn non_ascii() -> Result<()> {
    hangman(&["-w", "café"], "c\na\nf\né\n")?
        .success()
        .stdout(predicate::str::contains("_ _ _ _\n"))
        .stdout(predicate::str::contains("You guessed \"café\""));
    Ok(())
}

// --------------------------------------------------
#[test]
fn spaces_shown() -> Result<()> {
    hangman(&["-w", "ice cream"], "i\nc\ne\nr\na\nm\n")?
        .success()
        .stdout(predicate::str::contains("_ _ _   _ _ _ _ _"));
    Ok(())
}

// --------------------------------------------------
#[test]
fn loses() -> Result<()> {
    hangman(&["-w", "cat", "-m", "2"], "x\ny\n")?
        .failure()
        .code(1)
        .stderr("You lose, loser. The word was \"cat\".\n");
    Ok(())
}

// --------------------------------------------------
#[test]
fn quits() -> Result<()> {
    for input in ["!\n", "a\n!\n", ""] {
        hangman(&["-w", "cat"], input)?
            .failure()
            .code(1)
            .stderr("Now you'll never know the secret.\n");
    }
    Ok(())
}

// --------------------------------------------------
// 0.1.0 treated the end of the input as a guess, over and over; with a
// large --max it overflowed the stack.
#[test]
fn end_of_input_with_large_max() -> Result<()> {
    hangman(&["-w", "abc", "-m", "1000000"], "")?
        .failure()
        .code(1)
        .stderr("Now you'll never know the secret.\n");
    Ok(())
}

// --------------------------------------------------
// The same seed picks the same word; a lost game shows it.
#[test]
fn seed() -> Result<()> {
    // A letter in none of the words loses at once with -m 1
    let lose = |seed: &str| -> Result<String> {
        let out = Command::cargo_bin(PRG)?
            .args(["-f", "tests/inputs/words.txt", "-s", seed, "-m", "1"])
            .write_stdin("ж\n")
            .output()?;
        assert_eq!(out.status.code(), Some(1));
        Ok(String::from_utf8(out.stderr)?)
    };
    let first = lose("42")?;
    assert!(first.starts_with("You lose, loser. The word was"));
    assert_eq!(lose("42")?, first);
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_no_word() -> Result<()> {
    for args in [&["-w", ""][..], &["-w", "123"][..]] {
        hangman(args, "")?
            .failure()
            .code(1)
            .stderr(predicate::str::contains("has no letters to guess"));
    }
    for file in ["tests/inputs/numbers.txt", "tests/inputs/empty.txt"] {
        hangman(&["-f", file], "")?
            .failure()
            .code(1)
            .stderr(format!("{file}: no words to guess\n"));
    }
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_bad_args() -> Result<()> {
    for (args, expected) in [
        (&["-w", "a", "-f", "x"][..], "cannot be used with"),
        (&["-w", "cat", "-m", "0"][..], "invalid value '0'"),
        (&["-w", "cat", "-m", "abc"][..], "invalid value 'abc'"),
        (&["-w", "cat", "-s", "1"][..], "cannot be used with"),
    ] {
        hangman(args, "")?
            .failure()
            .code(2)
            .stderr(predicate::str::contains(expected));
    }
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_missing_file() -> Result<()> {
    hangman(&["-f", "no-such-file.txt"], "")?
        .failure()
        .code(1)
        .stderr(predicate::str::starts_with("no-such-file.txt: "));
    Ok(())
}

// --------------------------------------------------
#[test]
fn version() -> Result<()> {
    hangman(&["--version"], "")?
        .success()
        .stdout(format!("hangman {}\n", env!("CARGO_PKG_VERSION")));
    Ok(())
}

// --------------------------------------------------
// Without --word or --file, the word comes from /usr/share/dict/words,
// which many systems (Windows, some Linux installs) do not have.
#[test]
fn default_word_list() -> Result<()> {
    let words = std::path::Path::new("/usr/share/dict/words");
    if words.is_file() {
        hangman(&[], "!\n")?
            .failure()
            .code(1)
            .stdout(predicate::str::starts_with("Guess #1 "))
            .stderr("Now you'll never know the secret.\n");
    } else {
        hangman(&[], "")?.failure().code(1).stderr(
            "No word list at /usr/share/dict/words: give one with \
                --file, or a word with --word\n",
        );
    }
    Ok(())
}

// --------------------------------------------------
// Eight wrong guesses by default (10 before 0.2.0)
#[test]
fn default_max() -> Result<()> {
    hangman(&["-w", "cat"], "b\nd\ne\nf\ng\nh\ni\nj\n")?
        .failure()
        .code(1)
        .stdout(predicate::str::starts_with(
            "Guess #1 (8 wrong guesses left, ! to quit): _ _ _\n",
        ))
        .stdout(predicate::str::contains("(1 wrong guess left"))
        .stderr("You lose, loser. The word was \"cat\".\n");
    Ok(())
}
