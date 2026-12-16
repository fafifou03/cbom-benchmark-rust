use crate::*;
pub fn run() {
    let selected: &'static str = "FrodoKEM-640-AES";
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
