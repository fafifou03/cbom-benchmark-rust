use crate::*;
pub fn run() {
    let selected: fn() = block::<serpent::Serpent>;
    selected();
}
