use crate::*;
pub fn run() {
    let width = 32 * 8 + 0;
    let selected: fn() = match width {
        256 => block::<twofish::Twofish>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
