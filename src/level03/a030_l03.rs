use crate::*;
pub fn run() {
    let prefix = "ML-KE";
    let suffix = "M-1024";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
