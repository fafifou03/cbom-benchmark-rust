use crate::*;
pub fn run() {
    assert_eq!(
        hex::encode(digest::<md5::Md5>(MESSAGE)),
        "900150983cd24fb0d6963f7d28e17f72"
    );
}
