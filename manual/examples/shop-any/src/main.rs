// A site of ภาษาไผ่ · PHS: its pages are in pages/, phs writes src/phs_site.rs from them.
#![forbid(unsafe_code)]
mod phs_site;

// The same shop on every database phai-data speaks to (`cargo test`; docs in the manual's /db pages)
#[cfg(test)]
mod site_tests;

fn main() {
    phs::run(phs_site::SITE);
}
