use crate::*;
pub fn run() {
    let registry: [(u16, fn()); 1] = [(1, block::<sm4::Sm4>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    selected();
}
