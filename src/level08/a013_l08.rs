use crate::*;
fn dispatch(resolve: &dyn Fn() -> fn()) {
    let selected = resolve();
    selected();
}
pub fn run() {
    dispatch(&|| block::<camellia::Camellia256>);
}
