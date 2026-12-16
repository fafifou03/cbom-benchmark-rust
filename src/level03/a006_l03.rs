pub fn run() {
    let width = 48 * 8 + 0;
    let selected: fn(&mut rand_core::OsRng) -> p384::ecdh::EphemeralSecret = match width {
        384 => p384::ecdh::EphemeralSecret::random,
        _ => panic!("Unsupported width"),
    };
    let a = selected(&mut rand_core::OsRng);
    let b = selected(&mut rand_core::OsRng);
    let x = a.diffie_hellman(&b.public_key());
    let y = b.diffie_hellman(&a.public_key());
    assert_eq!(x.raw_secret_bytes(), y.raw_secret_bytes());
}
