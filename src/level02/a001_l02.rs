use crate::*;
pub fn run() {
    let selected: fn() = block::<aes::Aes128>;
    selected();
}
