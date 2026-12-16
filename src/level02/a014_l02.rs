use crate::*;
pub fn run() {
    let selected: fn() = block::<aria::Aria256>;
    selected();
}
