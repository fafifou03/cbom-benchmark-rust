use crate::*;
pub fn run() {
    let selected: fn() = block::<des::TdesEde3>;
    selected();
}
