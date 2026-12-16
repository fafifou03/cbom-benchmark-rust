use crate::*;
pub fn run() {
    let width = 24 * 8 + 0;
    let selected: fn() = match width {
        192 => block::<des::TdesEde3>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
