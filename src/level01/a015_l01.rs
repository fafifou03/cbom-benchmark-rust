use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("SM2").unwrap();
    assert_eq!(unsafe { bridge_op015(input.as_ptr()) }, 1);
}
