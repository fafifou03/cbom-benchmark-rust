use crate::*;
pub fn run() {
    let selected: fn() = block::<sm4::Sm4>;
    selected();
}
