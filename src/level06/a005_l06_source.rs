pub fn select() -> fn(&mut rand_core::OsRng) -> p256::ecdsa::SigningKey {
    p256::ecdsa::SigningKey::random
}
