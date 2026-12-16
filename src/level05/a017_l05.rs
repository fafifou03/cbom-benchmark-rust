use crate::*;
fn apply(selected: fn()) {
    selected();
}
pub fn run() {
    apply(block::<sm4::Sm4>);
}
