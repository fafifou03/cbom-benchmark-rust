pub fn run() {
    let value = std::fs::read_to_string("config/a006_l07.txt").unwrap();
    let selected: fn(&mut rand_core::OsRng) -> p384::ecdh::EphemeralSecret =
        match value.trim().parse::<usize>().unwrap() {
            384 => p384::ecdh::EphemeralSecret::random,
            _ => panic!("Unsupported width"),
        };
    let a = selected(&mut rand_core::OsRng);
    let b = selected(&mut rand_core::OsRng);
    let x = a.diffie_hellman(&b.public_key());
    let y = b.diffie_hellman(&a.public_key());
    assert_eq!(x.raw_secret_bytes(), y.raw_secret_bytes());
}
