use crate::*;
fn apply(selected: fn()) {
    selected();
}
pub fn run() {
    apply(block::<aes::Aes128>);
}
