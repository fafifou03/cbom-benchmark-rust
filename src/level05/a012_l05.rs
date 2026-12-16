use crate::*;
fn apply(selected: fn()) {
    selected();
}
pub fn run() {
    apply(authenticated::<chacha20poly1305::ChaCha20Poly1305>);
}
