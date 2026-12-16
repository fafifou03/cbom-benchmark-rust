use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("SecP384r1MLKEM1024").unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
