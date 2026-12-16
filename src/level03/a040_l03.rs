use crate::*;
pub fn run() {
    let prefix = "SecP384r1";
    let suffix = "MLKEM1024";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
