use crate::*;
pub fn run() {
    let width = 8 * 8 + 0;
    let selected: fn() = match width {
        64 => block::<des::Des>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
