use crate::*;
fn apply(selected: fn()) {
    selected();
}
pub fn run() {
    apply(authenticated::<aes_gcm::Aes256Gcm>);
}
