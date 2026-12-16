pub fn run() {
    let registry: [(
        u16,
        fn(&mut rand_core::OsRng) -> p384::ecdh::EphemeralSecret,
    ); 1] = [(1, p384::ecdh::EphemeralSecret::random)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    let a = selected(&mut rand_core::OsRng);
    let b = selected(&mut rand_core::OsRng);
    let x = a.diffie_hellman(&b.public_key());
    let y = b.diffie_hellman(&a.public_key());
    assert_eq!(x.raw_secret_bytes(), y.raw_secret_bytes());
}
