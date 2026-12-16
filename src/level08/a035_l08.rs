use crate::*;
fn dispatch(resolve: &dyn Fn() -> &'static str) {
    let selected = resolve();
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
pub fn run() {
    dispatch(&|| "FrodoKEM-640-AES");
}
