use crate::*;
pub fn run() {
    let width = 16 * 8 + 0;
    let selected: fn(&[u8]) -> Vec<u8> = match width {
        128 => digest::<md5::Md5>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "900150983cd24fb0d6963f7d28e17f72"
    );
}
