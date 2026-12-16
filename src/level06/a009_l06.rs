use crate::*;
#[path = "a009_l06_source.rs"]
mod source;
pub fn run() {
    assert_eq!(
        hex::encode(source::select()(MESSAGE)),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
