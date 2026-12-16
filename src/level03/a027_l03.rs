use crate::*;
pub fn run() {
    let width = 20 * 8 + 0;
    let selected: fn(&[u8]) -> Vec<u8> = match width {
        160 => digest::<sha1::Sha1>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
