use crate::*;
pub fn run() {
    let width = 32 * 8 + 0;
    let selected: fn() = match width {
        256 => authenticated::<chacha20poly1305::ChaCha20Poly1305>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
