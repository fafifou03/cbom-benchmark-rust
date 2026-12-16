use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<sm3::Sm3>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"
    );
}
