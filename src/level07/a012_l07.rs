use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a012_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        256 => authenticated::<chacha20poly1305::ChaCha20Poly1305>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
