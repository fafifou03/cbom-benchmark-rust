use crate::*;
#[path = "a027_l06_source.rs"]
mod source;
pub fn run() {
    assert_eq!(
        hex::encode(source::select()(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
