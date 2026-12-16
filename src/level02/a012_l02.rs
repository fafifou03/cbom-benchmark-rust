use crate::*;
pub fn run() {
    let selected: fn() = authenticated::<chacha20poly1305::ChaCha20Poly1305>;
    selected();
}
