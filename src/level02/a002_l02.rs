use crate::*;
pub fn run() {
    let selected: fn() = authenticated::<aes_gcm::Aes256Gcm>;
    selected();
}
