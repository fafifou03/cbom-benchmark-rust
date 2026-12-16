use crate::*;
fn apply(selected: fn()) {
    selected();
}
pub fn run() {
    apply(block::<camellia::Camellia256>);
}
