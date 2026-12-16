use crate::*;

pub fn run() {
    let input = std::ffi::CString::new("X25519MLKEM768").unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
