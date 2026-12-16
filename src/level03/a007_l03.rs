pub fn run() {
    let width = 31 * 8 + 7;
    let selected: fn(rand_core::OsRng) -> x25519_dalek::EphemeralSecret = match width {
        255 => x25519_dalek::EphemeralSecret::random_from_rng::<rand_core::OsRng>,
        _ => panic!("Unsupported width"),
    };
    let a = selected(rand_core::OsRng);
    let b = selected(rand_core::OsRng);
    let p = x25519_dalek::PublicKey::from(&a);
    let q = x25519_dalek::PublicKey::from(&b);
    assert_eq!(
        a.diffie_hellman(&q).as_bytes(),
        b.diffie_hellman(&p).as_bytes()
    );
}
