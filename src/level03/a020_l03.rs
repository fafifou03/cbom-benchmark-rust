use crate::*;
pub fn run() {
    let width = 20 * 8 + 0;
    let selected: fn(&[u8]) -> Vec<u8> = match width {
        160 => digest::<ripemd::Ripemd160>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"
    );
}
