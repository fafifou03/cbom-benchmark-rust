pub fn select() -> fn(rand_core::OsRng) -> x25519_dalek::EphemeralSecret {
    x25519_dalek::EphemeralSecret::random_from_rng::<rand_core::OsRng>
}
