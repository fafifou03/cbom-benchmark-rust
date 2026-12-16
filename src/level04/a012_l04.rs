use crate::*;
pub fn run() {
    let registry: [(u16, fn()); 1] = [(1, authenticated::<chacha20poly1305::ChaCha20Poly1305>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    selected();
}
