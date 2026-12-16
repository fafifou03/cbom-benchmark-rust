use crate::*;
fn dispatch(resolve: &dyn Fn() -> &'static str) {
    let selected = resolve();
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
pub fn run() {
    dispatch(&|| "Falcon-512");
}
