use anyhow::{Context, Result, bail};
use clap::Parser;
use rand::{Rng, SeedableRng, rngs::StdRng};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, BufRead, Write},
    path::Path,
    process::ExitCode,
};

/// The word list used without --word or --file, as on macOS and most
/// Linux systems
const DEFAULT_WORDS: &str = "/usr/share/dict/words";

#[derive(Debug, Parser)]
#[command(author, version)]
/// Hangman in the terminal
pub struct Args {
    /// Word to guess
    #[arg(short, long, value_name = "WORD", conflicts_with = "file")]
    word: Option<String>,

    /// File to pick the word from [default: /usr/share/dict/words]
    #[arg(short, long, value_name = "FILE")]
    file: Option<String>,

    /// Number of wrong guesses allowed
    #[arg(
        short,
        long = "max-guesses",
        value_name = "GUESSES",
        default_value_t = 10,
        value_parser = clap::value_parser!(u32).range(1..)
    )]
    max_misses: u32,

    /// Longest word to pick from the file, in letters
    // Word lists hold words of 20 letters and more, which make a long,
    // dull game; 8 by default.
    #[arg(
        short = 'l',
        long,
        value_name = "LETTERS",
        default_value_t = 8,
        value_parser = clap::value_parser!(u32).range(1..),
        conflicts_with = "word"
    )]
    max_length: u32,

    /// Random seed, to pick the same word from the file each time
    #[arg(short, long, value_name = "SEED", conflicts_with = "word")]
    seed: Option<u64>,
}

// --------------------------------------------------
/// Plays one game on the terminal. Winning exits 0; losing or quitting
/// prints to stderr and exits 1, as does an error.
pub fn run(args: Args) -> Result<ExitCode> {
    let max_len = args.max_length as usize;
    let word = match (args.word, args.file) {
        (Some(word), _) => word,
        (None, Some(file)) => pick_word(&file, max_len, args.seed)?,
        (None, None) => {
            // Many systems have no word list (Windows; some Linux
            // installs), so say what to do instead
            if !Path::new(DEFAULT_WORDS).is_file() {
                bail!(
                    "No word list at {DEFAULT_WORDS}: give one with \
                        --file, or a word with --word"
                );
            }
            pick_word(DEFAULT_WORDS, max_len, args.seed)?
        }
    };
    let mut game = Game::new(&word, args.max_misses)?;

    let end = play(&mut game, io::stdin().lock(), &mut io::stdout().lock())?;
    let secret = game.secret();
    Ok(match end {
        End::Won => {
            let n = game.turns;
            println!(
                "You guessed \"{secret}\" in {n} turn{}.",
                if n == 1 { "" } else { "s" }
            );
            ExitCode::SUCCESS
        }
        End::Lost => {
            eprintln!("You lose, loser. The word was \"{secret}\".");
            ExitCode::FAILURE
        }
        End::Quit => {
            eprintln!("Now you'll never know the secret.");
            ExitCode::FAILURE
        }
    })
}

/// How a game ended
#[derive(Debug, PartialEq)]
enum End {
    Won,
    Lost,
    /// "!" or the end of the input
    Quit,
}

/// The result of one guess
#[derive(Debug, PartialEq)]
enum Guess {
    Hit(char),
    Miss(char),
    /// Already guessed: free
    Repeat(char),
    /// Not exactly one letter: free
    Invalid,
}

/// One game: only letters are guessed; anything else in the word, such
/// as a space or a hyphen, is shown from the start.
#[derive(Debug)]
struct Game {
    /// Lowercase
    secret: Vec<char>,
    hits: BTreeSet<char>,
    /// In the order guessed
    misses: Vec<char>,
    max_misses: u32,
    /// Guesses that counted, right or wrong
    turns: u32,
}

impl Game {
    fn new(word: &str, max_misses: u32) -> Result<Game> {
        let secret: Vec<char> =
            word.trim().chars().flat_map(char::to_lowercase).collect();
        if !secret.iter().any(|c| c.is_alphabetic()) {
            bail!(r#"The word "{word}" has no letters to guess"#);
        }
        Ok(Game {
            secret,
            hits: BTreeSet::new(),
            misses: vec![],
            max_misses,
            turns: 0,
        })
    }

    /// Takes a guess as typed. Case does not matter.
    fn guess(&mut self, input: &str) -> Guess {
        let mut chars = input.chars().flat_map(char::to_lowercase);
        let letter = match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_alphabetic() => c,
            _ => return Guess::Invalid,
        };

        if self.hits.contains(&letter) || self.misses.contains(&letter) {
            return Guess::Repeat(letter);
        }
        self.turns += 1;
        if self.secret.contains(&letter) {
            self.hits.insert(letter);
            Guess::Hit(letter)
        } else {
            self.misses.push(letter);
            Guess::Miss(letter)
        }
    }

    fn is_shown(&self, c: char) -> bool {
        !c.is_alphabetic() || self.hits.contains(&c)
    }

    fn is_won(&self) -> bool {
        self.secret.iter().all(|&c| self.is_shown(c))
    }

    fn misses_left(&self) -> u32 {
        self.max_misses.saturating_sub(self.misses.len() as u32)
    }

    /// The word with a "_" for each letter not yet guessed
    fn board(&self) -> String {
        self.secret
            .iter()
            .map(|&c| if self.is_shown(c) { c } else { '_' }.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn secret(&self) -> String {
        self.secret.iter().collect()
    }
}

// --------------------------------------------------
/// Asks for guesses until the game ends. Each line of the input is one
/// guess; "!" or the end of the input quits.
fn play(
    game: &mut Game,
    mut input: impl BufRead,
    out: &mut impl Write,
) -> Result<End> {
    let mut line = vec![];
    loop {
        if game.is_won() {
            return Ok(End::Won);
        }
        let left = game.misses_left();
        if left == 0 {
            return Ok(End::Lost);
        }

        write!(
            out,
            "Guess #{} ({left} wrong guess{} left, ! to quit): {}",
            game.turns + 1,
            if left == 1 { "" } else { "es" },
            game.board()
        )?;
        if !game.misses.is_empty() {
            let misses: Vec<_> =
                game.misses.iter().map(char::to_string).collect();
            write!(out, "  Missed: {}", misses.join(" "))?;
        }
        writeln!(out)?;
        out.flush()?;

        line.clear();
        if input
            .read_until(b'\n', &mut line)
            .context("Failed to read a guess")?
            == 0
        {
            return Ok(End::Quit);
        }
        let text = String::from_utf8_lossy(&line);
        let typed = text.trim();
        if typed == "!" {
            return Ok(End::Quit);
        }

        match game.guess(typed) {
            Guess::Hit(_) => {}
            Guess::Miss(c) => {
                writeln!(out, r#"The letter "{c}" is not in it."#)?
            }
            Guess::Repeat(c) => {
                writeln!(out, r#"You already guessed "{c}"; try another."#)?
            }
            Guess::Invalid => {
                writeln!(out, r#"Guess "{typed}" is not one letter."#)?
            }
        }
    }
}

// --------------------------------------------------
fn pick_word(
    filename: &str,
    max_len: usize,
    seed: Option<u64>,
) -> Result<String> {
    let bytes = fs::read(filename).with_context(|| filename.to_string())?;
    let words = words(&String::from_utf8_lossy(&bytes), max_len);
    if words.is_empty() {
        bail!("{filename}: no words of {max_len} letters or fewer");
    }

    // The words are sorted, so a seed always picks the same one
    let mut rng = match seed {
        Some(seed) => StdRng::seed_from_u64(seed),
        None => StdRng::from_os_rng(),
    };
    let i = rng.random_range(0..words.len());
    Ok(words.into_iter().nth(i).expect("index in range"))
}

// --------------------------------------------------
/// The distinct words of the text, lowercase, with punctuation trimmed
/// from their ends. Words with anything but letters left (numbers,
/// "don't", "x-ray"), and words longer than `max_len` letters, are
/// skipped.
fn words(text: &str, max_len: usize) -> BTreeSet<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphabetic())
                .to_lowercase()
        })
        .filter(|word| {
            !word.is_empty()
                && word.chars().count() <= max_len
                && word.chars().all(char::is_alphabetic)
        })
        .collect()
}

// --------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{End, Game, Guess, pick_word, play, words};
    use pretty_assertions::assert_eq;
    use std::io::Cursor;

    fn game(word: &str, max: u32) -> Game {
        Game::new(word, max).unwrap()
    }

    fn play_lines(game: &mut Game, input: &str) -> (End, String) {
        let mut out = vec![];
        let end = play(game, Cursor::new(input.to_string()), &mut out).unwrap();
        (end, String::from_utf8(out).unwrap())
    }

    #[test]
    fn test_only_misses_count() {
        // 11 different letters, all right, with 10 misses allowed: 0.1.0
        // counted every guess, so this word could not be won.
        let mut g = game("abcdefghijk", 10);
        let (end, _) = play_lines(&mut g, "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\n");
        assert_eq!(end, End::Won);
        assert_eq!(g.turns, 11);

        let mut g = game("cat", 2);
        assert_eq!(g.guess("x"), Guess::Miss('x'));
        assert_eq!(g.misses_left(), 1);
        assert_eq!(g.guess("c"), Guess::Hit('c'));
        assert_eq!(g.misses_left(), 1);
        let (end, _) = play_lines(&mut g, "z\n");
        assert_eq!(end, End::Lost);
    }

    #[test]
    fn test_free_guesses() {
        let mut g = game("cat", 1);
        assert_eq!(g.guess("c"), Guess::Hit('c'));
        for typed in ["c", "C", "", "ab", "1", "!?", " "] {
            let want = if typed.eq_ignore_ascii_case("c") {
                Guess::Repeat('c')
            } else {
                Guess::Invalid
            };
            assert_eq!(g.guess(typed), want, "{typed:?}");
        }
        assert_eq!(g.guess("x"), Guess::Miss('x'));
        assert_eq!(g.guess("x"), Guess::Repeat('x'));
        assert_eq!((g.turns, g.misses_left()), (2, 0));
    }

    #[test]
    fn test_case() {
        let mut g = game("Hello", 10);
        assert_eq!(g.secret(), "hello");
        assert_eq!(g.guess("H"), Guess::Hit('h'));
        assert_eq!(g.guess("L"), Guess::Hit('l'));
        assert_eq!(g.board(), "h _ l l _");
    }

    #[test]
    fn test_unicode() {
        let mut g = game("café", 10);
        assert_eq!(g.board(), "_ _ _ _");
        assert_eq!(g.guess("É"), Guess::Hit('é'));
        let (end, _) = play_lines(&mut g, "c\na\nf\n");
        assert_eq!(end, End::Won);
    }

    #[test]
    fn test_non_letters_shown() {
        let mut g = game("ice-cream bar", 10);
        assert_eq!(g.board(), "_ _ _ - _ _ _ _ _   _ _ _");
        let (end, _) = play_lines(&mut g, "i\nc\ne\nr\na\nm\nb\n");
        assert_eq!(end, End::Won);
    }

    #[test]
    fn test_no_letters() {
        for word in ["", "  ", "123", "---"] {
            assert!(Game::new(word, 10).is_err(), "{word:?}");
        }
    }

    #[test]
    fn test_play_output() {
        let mut g = game("cat", 3);
        let (end, out) = play_lines(&mut g, "x\nC\nc\nzz\na\nt\n");
        assert_eq!(end, End::Won);
        assert_eq!(
            out,
            "Guess #1 (3 wrong guesses left, ! to quit): _ _ _\n\
             The letter \"x\" is not in it.\n\
             Guess #2 (2 wrong guesses left, ! to quit): _ _ _  Missed: x\n\
             Guess #3 (2 wrong guesses left, ! to quit): c _ _  Missed: x\n\
             You already guessed \"c\"; try another.\n\
             Guess #3 (2 wrong guesses left, ! to quit): c _ _  Missed: x\n\
             Guess \"zz\" is not one letter.\n\
             Guess #3 (2 wrong guesses left, ! to quit): c _ _  Missed: x\n\
             Guess #4 (2 wrong guesses left, ! to quit): c a _  Missed: x\n"
        );
        assert_eq!(g.turns, 4);
    }

    #[test]
    fn test_quit() {
        assert_eq!(play_lines(&mut game("cat", 3), "a\n!\n").0, End::Quit);
        // The end of the input quits; 0.1.0 counted it as a guess
        // forever, and with a large -m overflowed the stack.
        assert_eq!(play_lines(&mut game("cat", u32::MAX), "").0, End::Quit);
        assert_eq!(play_lines(&mut game("cat", 3), "a").0, End::Quit);
    }

    #[test]
    fn test_input_not_utf8() {
        let mut g = game("cat", 3);
        let mut out = vec![];
        let end =
            play(&mut g, Cursor::new(b"\xff\nc\na\nt\n"), &mut out).unwrap();
        assert_eq!(end, End::Won);
        assert_eq!(g.turns, 3);
    }

    #[test]
    fn test_words() {
        let text = "The cat, the HAT; don't x-ray 42 ---\nnaïve \"Hat\"";
        assert_eq!(
            words(text, 8).into_iter().collect::<Vec<_>>(),
            ["cat", "hat", "naïve", "the"]
        );
        assert!(words("123 --- ...", 8).is_empty());

        // At most 8 letters, counted as characters, not bytes
        assert_eq!(
            words("eightish ninefolds éééééééé ééééééééé", 8)
                .into_iter()
                .collect::<Vec<_>>(),
            ["eightish", "éééééééé"]
        );
        assert!(words("", 8).is_empty());
        assert_eq!(
            words("a bb ccc dddd", 2).into_iter().collect::<Vec<_>>(),
            ["a", "bb"]
        );
    }

    #[test]
    fn test_pick_word() {
        let file = "tests/inputs/words.txt";
        let first = pick_word(file, 8, Some(1)).unwrap();
        for _ in 0..5 {
            assert_eq!(pick_word(file, 8, Some(1)).unwrap(), first);
        }
        // Different seeds pick different words, at least sometimes
        let picked: std::collections::BTreeSet<_> = (0..20)
            .map(|s| pick_word(file, 8, Some(s)).unwrap())
            .collect();
        assert!(picked.len() > 1);

        assert!(pick_word("tests/inputs/numbers.txt", 8, None).is_err());
        assert!(pick_word("no-such-file.txt", 8, None).is_err());
        // words.txt has no 1-letter word and one of 2 letters, "my"
        assert!(pick_word(file, 1, None).is_err());
        assert_eq!(pick_word(file, 2, Some(1)).unwrap(), "my");
    }
}
