//! phs-fuzz: every reader of PHS that a visitor (or a file from elsewhere) can reach, given
//! changed inputs through phai-fuzz (docs/blueprint.md 6.1, p2). A development tool: it is not
//! in the `phs` that is installed.
//!
//!   phs-fuzz list
//!   phs-fuzz all [--minutes M] [--only a,b] [--out DIR]    every reader M minutes, in blocks
//!   phs-fuzz run NAME [--seed S] [--from K] [--iters N]   one block
//!   phs-fuzz replay NAME FILE                             one input again
//!
//! A reader fails not only by panicking or hanging: each target also checks what its reader
//! promises (a decoded path has no `..`, a public file is inside public/, an unpacked .phsa
//! wrote nothing outside its folder, escaped text has no `<`), and panics when it does not.
//! Every input found becomes a test in tests/found.rs.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../../phs/src/conf.rs"]
mod conf;
#[allow(dead_code)]
#[path = "../../phs/src/phsa.rs"]
mod phsa;
#[allow(dead_code)]
mod readers;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(phai_fuzz::main_with(&a, readers::all, &[]));
}
