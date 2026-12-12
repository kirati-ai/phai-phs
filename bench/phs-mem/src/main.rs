#![forbid(unsafe_code)]
mod phs_site;

fn main() {
    phs::run(phs_site::SITE);
}
