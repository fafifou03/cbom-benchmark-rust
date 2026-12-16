use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a004_l07.txt").unwrap();
    let input = std::ffi::CString::new(value.trim()).unwrap();
    assert_eq!(unsafe { bridge_op004(input.as_ptr()) }, 1);
}
