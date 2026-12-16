use crate::*;
fn apply(selected: fn(&[u8]) -> Vec<u8>) {
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
pub fn run() {
    apply(digest::<sha1::Sha1>);
}
