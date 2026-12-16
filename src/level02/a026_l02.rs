use crate::*;
pub fn run() {
    let selected: fn(&[u8]) -> Vec<u8> = digest::<md5::Md5>;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "900150983cd24fb0d6963f7d28e17f72"
    );
}
