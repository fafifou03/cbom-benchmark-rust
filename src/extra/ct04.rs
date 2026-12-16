use crate::*;

pub fn run() {
    assert_eq!(unsafe { bridge_reference() }, 1);
}
