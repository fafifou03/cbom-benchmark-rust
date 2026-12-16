use crate::*;
pub fn run() {
    let selected: fn() = block::<camellia::Camellia256>;
    selected();
}
