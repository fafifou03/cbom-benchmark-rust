use crate::*;
pub fn select() -> fn(&[u8]) -> Vec<u8> {
    digest::<md5::Md5>
}
