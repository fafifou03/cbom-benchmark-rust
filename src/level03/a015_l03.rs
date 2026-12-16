use crate::*;
pub fn run() {
    let prefix = "S";
    let suffix = "M2";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_op015(input.as_ptr()) }, 1);
}
