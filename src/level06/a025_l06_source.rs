use crate::*;
use rc4::KeyInit;
pub fn select() -> fn(&rc4::Key<rc4::consts::U16>) -> rc4::Rc4<rc4::consts::U16> {
    rc4::Rc4::<rc4::consts::U16>::new
}
