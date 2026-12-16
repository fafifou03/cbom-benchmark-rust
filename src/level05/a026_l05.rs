use crate::*;
fn apply(selected: fn(&[u8]) -> Vec<u8>) {
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "900150983cd24fb0d6963f7d28e17f72"
    );
}
pub fn run() {
    apply(digest::<md5::Md5>);
}
