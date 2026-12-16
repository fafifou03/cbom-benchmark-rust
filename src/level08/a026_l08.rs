use crate::*;
fn dispatch(resolve: &dyn Fn() -> fn(&[u8]) -> Vec<u8>) {
    let selected = resolve();
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "900150983cd24fb0d6963f7d28e17f72"
    );
}
pub fn run() {
    dispatch(&|| digest::<md5::Md5>);
}
