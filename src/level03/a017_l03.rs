use crate::*;
pub fn run() {
    let width = 16 * 8 + 0;
    let selected: fn() = match width {
        128 => block::<sm4::Sm4>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
