use crate::*;
pub fn run() {
    let selected: &'static str = "SM2";
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_op015(input.as_ptr()) }, 1);
}
