use crate::*;
pub fn select() -> fn() {
    authenticated::<chacha20poly1305::ChaCha20Poly1305>
}
