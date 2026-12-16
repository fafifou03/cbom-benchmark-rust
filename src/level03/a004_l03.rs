use crate::*;
pub fn run() {
    let prefix = "R";
    let suffix = "SA";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_op004(input.as_ptr()) }, 1);
}
