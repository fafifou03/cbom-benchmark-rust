use crate::*;
fn dispatch(resolve: &dyn Fn() -> fn(&[u8]) -> Vec<u8>) {
    let selected = resolve();
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
pub fn run() {
    dispatch(&|| digest::<sha1::Sha1>);
}
