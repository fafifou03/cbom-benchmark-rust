pub fn select() -> fn(&mut rand_core::OsRng) -> p384::ecdh::EphemeralSecret {
    p384::ecdh::EphemeralSecret::random
}
