use crate::*;
pub fn run() {
    let selected: fn(&[u8]) -> Vec<u8> = digest::<sha1::Sha1>;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
