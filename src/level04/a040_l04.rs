use crate::*;
pub fn run() {
    let registry: [(u16, &'static str); 1] = [(1, "SecP384r1MLKEM1024")];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
