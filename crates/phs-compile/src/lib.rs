//! ภาษาไผ่ · PHS: the compiler of `.phs` pages (docs/phs.md).
//!
//! A page goes through four steps, each its own module:
//! 1. [`tags`] reads the text into pieces: plain text and the tags `<?= ?>`, `<?raw ?>`, `<?phs ?>`,
//!    `<?part ?>`, `<?# ?>`, `<?debug ?>`, `<?slot ?>` (docs/phs.md 2), and drops lines that hold only
//!    statements (8).
//! 2. [`rust`] reads the Rust inside the tags and refuses what a page may not do (docs/phs.md 3).
//! 3. [`html`] follows the HTML around the tags (the WHATWG tokenizer's states) and [`page`] gives
//!    every value its place: text, attribute, URL, script; or refuses the build (docs/phs.md 5).
//! 4. [`gen`] writes the Rust, with a map from every line it writes back to the page's own line.
//!
//! [`site`] does it for a whole site: finds the pages, layouts and parts, and writes the routes.

#![forbid(unsafe_code)]

pub mod gen;
pub mod html;
pub mod page;
pub mod rust;
pub mod site;
pub mod tags;

use std::fmt;

/// A place in a source file: line and column from 1, the column counted in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Pos {
    pub line: u32,
    pub col: u32,
}

impl Pos {
    pub fn new(line: u32, col: u32) -> Pos {
        Pos { line, col }
    }

    /// The place after `text`, read from here.
    pub fn after(mut self, text: &str) -> Pos {
        for c in text.chars() {
            if c == '\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
        }
        self
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// Why a page cannot be built: where, in Thai and in English.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The file, as the site names it (`pages/shop.phs`).
    pub file: String,
    pub pos: Pos,
    pub th: String,
    pub en: String,
}

impl Error {
    pub fn new(pos: Pos, th: impl Into<String>, en: impl Into<String>) -> Error {
        Error { file: String::new(), pos, th: th.into(), en: en.into() }
    }

    pub fn in_file(mut self, file: &str) -> Error {
        if self.file.is_empty() {
            self.file = file.to_string();
        }
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}\n    {}", self.file, self.pos, self.th, self.en)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
