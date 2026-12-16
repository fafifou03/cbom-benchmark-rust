use crate::*;
pub fn run() {
    assert_eq!(
        hex::encode(digest::<sha1::Sha1>(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
