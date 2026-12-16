use crate::*;
fn dispatch(resolve: &dyn Fn() -> fn()) {
    let selected = resolve();
    selected();
}
pub fn run() {
    dispatch(&|| authenticated::<chacha20poly1305::ChaCha20Poly1305>);
}
