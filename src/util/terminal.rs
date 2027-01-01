//! `Terminal` — helpers for the examples' REPLs.
//!
//! Everything that reads stdin or writes stdout is behind the `terminal`
//! feature, so the kernel build does no console I/O. `index_cleaner` is pure
//! and stays available; the kernel parses card strings with it.
//! See `docs/audits/KERNEL_PURITY_AUDIT.md` §4, fix 2.

#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
use crate::PKError;
#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
use std::str::FromStr;

#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
use crate::analysis::gto::combos::Combos;
#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
use crate::cards::Cards;
#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
use crate::prelude::HoleCards;
#[cfg(all(feature = "entropy", not(target_arch = "wasm32")))]
use rand::prelude::*;
#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
use std::io::{BufRead, Write, stdin, stdout};
#[cfg(all(unix, feature = "terminal"))]
use termion::input::TermRead;
#[cfg(all(unix, feature = "terminal"))]
use termion::raw::IntoRawMode;

pub struct Terminal;

impl Terminal {
    /// Cleans up the `Card` index string by replacing commas and dashes with spaces.
    ///
    /// ```
    /// use std::str::FromStr;
    /// use pkcore::card::Card;
    /// use pkcore::cards::Cards;
    ///
    /// let expected = Cards::from(vec![Card::ACE_SPADES, Card::ACE_HEARTS,Card::ACE_DIAMONDS, Card::KING_DIAMONDS]);
    ///
    /// assert_eq!(expected, Cards::from_str("A♠ A♥ A♦ K♦").unwrap());
    /// assert_eq!(expected, Cards::from_str("A♠ A♥ - A♦ K♦").unwrap());
    /// assert_eq!(expected, Cards::from_str("A♠ A♥,A♦ K♦").unwrap());
    /// ```
    #[must_use]
    pub fn index_cleaner(index: &str) -> String {
        index.replace([',', '-'], " ")
    }

    /// # Errors
    ///
    /// If unable to read input.
    #[cfg(all(unix, feature = "terminal"))]
    pub fn pause(prompt: &str) -> std::io::Result<()> {
        let mut stdout = stdout().into_raw_mode()?;
        write!(stdout, "{prompt}")?;
        stdout.flush()?;
        if let Some(key_res) = stdin().keys().next() {
            key_res?;
        }
        Ok(())
    }

    /// Without OS entropy (the `entropy` feature off, or wasm) the face is fixed.
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §4, fix 8: `rand::rng()` reads OS entropy, so the random faces
    // (here and in `random_sad`) need `entropy`.
    #[cfg(any(target_arch = "wasm32", not(feature = "entropy")))]
    #[must_use]
    pub fn random_happy() -> char {
        '😀'
    }

    #[cfg(all(feature = "entropy", not(target_arch = "wasm32")))]
    #[must_use]
    pub fn random_happy() -> char {
        let happy_faces = [
            '😀', '😃', '😄', '😁', '😊', '🙂', '😇', '🤗', '🤩', '🥳', '🎉', '🥰', '😍', '🤩', '🤑', '🤠', '🥳', '😈',
            '😺',
        ];
        let random_index = rand::rng().random_range(0..happy_faces.len());
        happy_faces[random_index]
    }

    /// Without OS entropy (the `entropy` feature off, or wasm) the face is fixed.
    #[cfg(any(target_arch = "wasm32", not(feature = "entropy")))]
    #[must_use]
    pub fn random_sad() -> char {
        '😢'
    }

    #[cfg(all(feature = "entropy", not(target_arch = "wasm32")))]
    #[must_use]
    pub fn random_sad() -> char {
        let sad_faces = [
            '🙃', '🤪', '😢', '😭', '😞', '😔', '😟', '😕', '🤔', '🤮', '🥶', '🫨', '🤡', '😱', '😫', '😖', '🫡', '👿',
            '🥸', '💩', '😕', '🤔', '🤬', '😿', '🙀',
        ];
        let random_index = rand::rng().random_range(0..sad_faces.len());
        sad_faces[random_index]
    }

    /// # Panics
    ///
    /// If it somehow wigs out on the input.
    #[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
    #[must_use]
    pub fn receive_cards(prompt: &str) -> Option<Cards> {
        print!("{prompt}");
        let _ = stdout().flush();
        let mut input_text = String::new();
        stdin().read_line(&mut input_text).unwrap_or_default();

        Cards::from_str(input_text.as_str()).ok()
    }

    /// # Errors
    ///
    /// `PKError::InvalidIndex` if `str` doesn't translate into `Cards`
    /// `PKError::InvalidCardCount` if number of cards isn't divisible by two
    #[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
    pub fn receive_cards_in_twos(prompt: &str) -> Result<HoleCards, PKError> {
        let Some(cards) = Terminal::receive_cards(prompt) else {
            return Err(PKError::InvalidCardIndex);
        };

        HoleCards::try_from(cards)
    }

    /// # Errors
    ///
    /// `PKError::InvalidIO` if the input cannot be read, or the parse error of the range.
    #[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
    pub fn receive_range(prompt: &str) -> Result<Combos, PKError> {
        Self::receive_range_from(&mut stdin().lock(), prompt)
    }

    #[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
    fn receive_range_from<R: BufRead>(reader: &mut R, prompt: &str) -> Result<Combos, PKError> {
        print!("{prompt}");
        let _ = stdout().flush();
        let mut input_text = String::new();
        reader.read_line(&mut input_text).map_err(|_| PKError::InvalidIO)?;

        Combos::from_str(input_text.trim())
    }

    /// Then goal of the functions in this module is to isolate and standardize the patterns we've been
    /// using in our example files.
    ///
    /// TODO use [RustyLine](https://github.com/kkawakam/rustyline)
    ///
    /// # Errors
    ///
    /// [`PKError::InvalidIO`] if stdin cannot be read. Text that is not a
    /// number reads as `0`.
    #[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
    pub fn receive_usize(prompt: &str) -> Result<usize, PKError> {
        Self::receive_usize_from(&mut stdin().lock(), prompt)
    }

    /// [`Terminal::receive_usize`] over any reader, so the parsing can be
    /// tested without a terminal.
    ///
    /// # Errors
    ///
    /// [`PKError::InvalidIO`] if `reader` fails.
    #[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
    pub fn receive_usize_from<R: BufRead>(reader: &mut R, prompt: &str) -> Result<usize, PKError> {
        print!("{prompt}");
        let _ = stdout().flush();
        let mut input_text = String::new();
        reader.read_line(&mut input_text).map_err(|_| PKError::InvalidIO)?;
        Ok(input_text.trim().parse::<usize>().unwrap_or_default())
    }

    /// # Errors
    ///
    /// `PKError::NotEnoughCards` if `Cards` is less than `x`.
    /// `PKError::TooManyCards` if `Cards` is greater than `x`.
    /// `PKError::InvalidIndex` if the string entered isn't a valid `Cards` index.
    #[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
    pub fn receive_x_cards(prompt: &str, x: usize) -> Result<Cards, PKError> {
        if x < 1 {
            return Err(PKError::NotEnoughCards);
        }
        if x > 52 {
            return Err(PKError::TooManyCards);
        }

        let Some(cards) = Terminal::receive_cards(prompt) else {
            return Err(PKError::InvalidCardIndex);
        };

        if cards.len() < x {
            return Err(PKError::NotEnoughCards);
        }
        if cards.len() > x {
            return Err(PKError::TooManyCards);
        }
        Ok(cards)
    }
}

#[cfg(all(test, feature = "terminal", not(target_arch = "wasm32")))]
#[allow(non_snake_case)]
mod util__terminal_tests {
    use super::*;
    use std::io::{self, BufRead, Cursor, Read};

    struct BrokenStdin;

    impl Read for BrokenStdin {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("stdin is closed"))
        }
    }

    impl BufRead for BrokenStdin {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            Err(io::Error::other("stdin is closed"))
        }

        fn consume(&mut self, _amt: usize) {}
    }

    #[test]
    fn receive_range_from__reads_the_input_not_the_prompt() {
        let range = Terminal::receive_range_from(&mut Cursor::new("QQ+, AKs\n"), "AA");
        assert_eq!(Combos::from_str("QQ+, AKs"), range);
    }

    #[test]
    fn receive_usize_from__parses_a_number() {
        assert_eq!(Ok(42), Terminal::receive_usize_from(&mut Cursor::new("42\n"), ""));
    }

    #[test]
    fn receive_usize_from__non_number_is_zero() {
        assert_eq!(Ok(0), Terminal::receive_usize_from(&mut Cursor::new("lots\n"), ""));
    }

    #[test]
    fn receive_usize_from__read_error_is_invalid_io() {
        assert_eq!(
            Err(PKError::InvalidIO),
            Terminal::receive_usize_from(&mut BrokenStdin, "")
        );
    }
}
