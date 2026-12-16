use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("SecP256r1MLKEM768").unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
