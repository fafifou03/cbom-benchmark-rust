use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("FrodoKEM-640-AES").unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
