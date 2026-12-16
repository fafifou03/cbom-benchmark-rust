fn dispatch(resolve: &dyn Fn() -> fn(rand_core::OsRng) -> x25519_dalek::EphemeralSecret) {
    let selected = resolve();
    let a = selected(rand_core::OsRng);
    let b = selected(rand_core::OsRng);
    let p = x25519_dalek::PublicKey::from(&a);
    let q = x25519_dalek::PublicKey::from(&b);
    assert_eq!(
        a.diffie_hellman(&q).as_bytes(),
        b.diffie_hellman(&p).as_bytes()
    );
}
pub fn run() {
    dispatch(&|| x25519_dalek::EphemeralSecret::random_from_rng::<rand_core::OsRng>);
}
