use crate::*;
pub fn select() -> fn() {
    authenticated::<aes_gcm::Aes256Gcm>
}
