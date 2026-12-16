use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("RSA").unwrap();
    assert_eq!(unsafe { bridge_op004(input.as_ptr()) }, 1);
}
