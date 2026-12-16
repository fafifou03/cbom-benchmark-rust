use crate::*;
pub fn run() {
    let width = 16 * 8 + 0;
    let selected: fn() = match width {
        128 => block::<aes::Aes128>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
