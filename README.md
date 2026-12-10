# rust-hangman

Hangman in the terminal, written in Rust.

## Build

```
$ cargo install --locked --path .
```

This program is not on crates.io; the name `hangman` there belongs to another crate.

## Usage

```
$ hangman -h
Hangman in the terminal

Usage: hangman [OPTIONS]

Options:
  -w, --word <WORD>            Word to guess
  -f, --file <FILE>            File to pick the word from [default: /usr/share/dict/words]
  -m, --max-guesses <GUESSES>  Number of wrong guesses allowed [default: 10]
  -l, --max-length <LETTERS>   Longest word to pick from the file, in letters [default: 8]
  -s, --seed <SEED>            Random seed, to pick the same word from the file each time
  -h, --help                   Print help
  -V, --version                Print version
```

Give the word with `-w`, or a file with `-f` to have a word picked at random from it.
With neither, the word comes from `/usr/share/dict/words`, the word list on macOS and most Linux systems (on Debian and Ubuntu, install `wamerican` if it is missing).
Words from a file are lowercased, with punctuation trimmed from their ends; words with anything but letters left (numbers, "don't"), and words of more than 8 letters (`-l` to change that), are skipped.
A word given with `-w` can be any length.
`-s` picks the same word from the same file each time.

Type one letter per guess; case does not matter, and any letter (such as "é") can be guessed.
Only wrong guesses count against `-m`. A letter already guessed, or anything that is not one letter, is free.
Anything in the word that is not a letter, such as a space or a hyphen, is shown from the start.
Type `!`, or end the input (Ctrl-D), to quit.

Here is a game, with the guesses (typed after each prompt) left out:

```
$ hangman -w rust
Guess #1 (10 wrong guesses left, ! to quit): _ _ _ _
The letter "e" is not in it.
Guess #2 (9 wrong guesses left, ! to quit): _ _ _ _  Missed: e
Guess #3 (9 wrong guesses left, ! to quit): r _ _ _  Missed: e
You already guessed "e"; try another.
Guess #3 (9 wrong guesses left, ! to quit): r _ _ _  Missed: e
The letter "x" is not in it.
Guess #4 (8 wrong guesses left, ! to quit): r _ _ _  Missed: e x
Guess #5 (8 wrong guesses left, ! to quit): r u _ _  Missed: e x
Guess "st" is not one letter.
Guess #5 (8 wrong guesses left, ! to quit): r u _ _  Missed: e x
Guess #6 (8 wrong guesses left, ! to quit): r u s _  Missed: e x
You guessed "rust" in 6 turns.
```

Winning exits with status 0; losing or quitting prints to standard error and exits with status 1.

## Author

Ken Youens-Clark <kyclark@gmail.com>
