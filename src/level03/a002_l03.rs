use crate::*;
pub fn run() {
    let width = 32 * 8 + 0;
    let selected: fn() = match width {
        256 => authenticated::<aes_gcm::Aes256Gcm>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
