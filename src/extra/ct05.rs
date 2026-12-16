use crate::*;

pub fn run() {
    assert_eq!(unsafe { bridge_compare() }, 1);
}
