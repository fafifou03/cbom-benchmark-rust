use crate::*;
fn apply(selected: &'static str) {
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
pub fn run() {
    apply("FrodoKEM-640-AES");
}
