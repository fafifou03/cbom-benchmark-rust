use crate::*;
fn apply(selected: fn(&[u8]) -> Vec<u8>) {
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"
    );
}
pub fn run() {
    apply(digest::<sm3::Sm3>);
}
