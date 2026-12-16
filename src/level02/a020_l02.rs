use crate::*;
pub fn run() {
    let selected: fn(&[u8]) -> Vec<u8> = digest::<ripemd::Ripemd160>;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"
    );
}
