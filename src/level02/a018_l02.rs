use crate::*;
pub fn run() {
    let selected: fn() = block::<twofish::Twofish>;
    selected();
}
