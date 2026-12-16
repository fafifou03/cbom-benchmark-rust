use crate::*;
pub fn run() {
    let selected: fn() = block::<des::Des>;
    selected();
}
