# Changelog

hangman is not published on crates.io; versions are only tags here.

## [0.2.0] - 2026-12-10

### Changed

- `--max` is now `--max-guesses` (`-m` is unchanged).
- Only wrong guesses count against `--max-guesses`. Before, right ones did too,
  so a word with more different letters than `--max-guesses` could not be won.
- A letter already guessed, and anything that is not one letter, no
  longer use up a guess.
- Guesses are not case-sensitive, and words given with `--word` are
  lowercased like those from `--file`.
- Spaces, hyphens, and other non-letters in the word are shown from the
  start instead of having to be guessed (which was impossible).
- `--file` keeps words in any alphabet (`naïve` was read as `nave`) and
  skips words with digits or inner punctuation.
- `--max-guesses` must be a whole number of at least 1; `0` lost at once, and
  a bad value silently became 10.
- License: BSD-3-Clause (was MIT).
- Moved to clap 4, which drops the `ansi_term` (RUSTSEC-2021-0139) and
  `atty` (RUSTSEC-2021-0145) dependencies, and from `itertools`.
  `Cargo.lock` is committed.

### Fixed

- Words with letters outside ASCII can be won (`café` showed 5 blanks,
  and `é` was refused as 2 characters).
- An empty word, or a file whose words had no letters, was won in 0
  turns; an empty file panicked. Both are now errors.
- The end of the input quits instead of using up every guess; with a
  large `--max-guesses` it overflowed the stack.
- `--seed` works, and picks the same word every time.
- `--version` shows the package version; the board has no stray spaces
  at its ends.

### Added

- Without `--word` or `--file`, the word is picked from
  `/usr/share/dict/words`; if there is none, the error says to use
  `--file` or `--word`.
- Words picked from a file have at most 8 letters, or as many as
  `-l`/`--max-length` says.
- Wrong letters so far are listed with each guess.
- Tests and CI on Linux, macOS, and Windows.

## [0.1.0] - 2021-08-12

Initial version.
