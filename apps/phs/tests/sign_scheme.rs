//! The compiler writes `phs::sign::Seal { scheme, .. }` into every site, and the runtime refuses a
//! site whose scheme is not its own (crates/phs/src/sign.rs): the two numbers must move together.

#[test]
fn the_compiler_and_the_runtime_sign_by_the_same_scheme() {
    assert_eq!(phs_compile::site::SIGN_SCHEME, phs::sign::SCHEME);
    assert_eq!(phs::sign::Seal::CODE.scheme, phs::sign::SCHEME);
}
