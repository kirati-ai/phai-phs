// ร้านไผ่: a site of ภาษาไผ่ · PHS. Its pages are in pages/; phs writes src/phs_site.rs from them.
#![forbid(unsafe_code)]
mod phs_site;

fn main() {
    phs::run(phs_site::SITE);
}
