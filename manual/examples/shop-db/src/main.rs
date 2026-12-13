// A site of ภาษาไผ่ · PHS: its pages are in pages/, phs writes src/phs_site.rs from them.
#![forbid(unsafe_code)]
mod phs_site;

// Phai SQL as this site uses it: many threads, transactions, encryption, backups... (`cargo test`)
#[cfg(test)]
mod site_tests;

fn main() {
    phs::run(phs_site::SITE);
}
