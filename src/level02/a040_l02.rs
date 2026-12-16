use crate::*;
pub fn run() {
    let selected: &'static str = "SecP384r1MLKEM1024";
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
