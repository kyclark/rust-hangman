# hangman

Hangman in the terminal. The logic is in `src/lib.rs`; `src/main.rs`
only parses the arguments and calls `run()`. Only `Args` and `run` are
public.

## Decisions (the user's)

- Not published: the crate name `hangman` on crates.io belongs to
  someone else. `Cargo.toml` has `publish = false`, and there is no
  release workflow. Do not add one without asking.
- Only wrong guesses count against `--max-guesses`. A repeated letter, or
  anything that is not exactly one letter, is free.
- License: BSD-3-Clause.

## Behavior

- `Game` holds the lowercase word as `char`s, so any alphabet works.
  Only `char::is_alphabetic` letters are guessed; anything else in the
  word (spaces, hyphens) is shown from the start. A word with no
  letters is an error.
- `play()` reads one guess per line from any `BufRead` and writes to
  any `Write`, so the unit tests play whole games. It loops (0.1.0
  recursed once per guess and could overflow the stack). `!` or the
  end of the input quits; input need not be UTF-8.
- Winning prints to stdout and exits 0. Losing or quitting prints to
  stderr and exits 1, as do errors; clap's argument errors exit 2.
- Without `--word` or `--file`, the word comes from `DEFAULT_WORDS`
  (`/usr/share/dict/words`). `--file` has no clap default, so `run()`
  can tell the two apart and say what to do when the list is missing.
  The CLI test `default_word_list` checks whichever case the machine
  has (Windows and some CI images have no list).
- `words()` keeps the distinct words of a file, lowercased and with
  punctuation trimmed from their ends, skipping any with other
  characters left or more than `--max-length` letters (default 8, the
  user's choice), counted as chars. `--word` has no length limit, and
  `-l` and `-s` cannot be used with it. They are in a `BTreeSet`, so `--seed` always picks
  the same word (with this `Cargo.lock`: `rand` may change `StdRng`).

## Development

- `cargo test` runs the unit tests in `src/lib.rs` and the CLI tests in
  `tests/cli.rs` (inputs in `tests/inputs/`).
- `.gitattributes` keeps `tests/inputs` byte for byte on Windows.
- CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, then tests,
  clippy (`-D warnings`), and `cargo install --locked` on Linux, macOS,
  and Windows, on pushes, pull requests, and monthly. Run `cargo fmt`
  (80 columns, `rustfmt.toml`) and
  `cargo clippy --all-targets -- -D warnings` before committing.
- `Cargo.lock` is committed; use `--locked` so it is what gets tested.
- The README's help text and sample game are real output; rerun them
  after changing output.
