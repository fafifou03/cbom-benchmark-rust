pub fn run() {
    let registry: [(u16, fn(rand_core::OsRng) -> x25519_dalek::EphemeralSecret); 1] = [(
        1,
        x25519_dalek::EphemeralSecret::random_from_rng::<rand_core::OsRng>,
    )];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    let a = selected(rand_core::OsRng);
    let b = selected(rand_core::OsRng);
    let p = x25519_dalek::PublicKey::from(&a);
    let q = x25519_dalek::PublicKey::from(&b);
    assert_eq!(
        a.diffie_hellman(&q).as_bytes(),
        b.diffie_hellman(&p).as_bytes()
    );
}
