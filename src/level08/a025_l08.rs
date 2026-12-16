use crate::*;
use rc4::KeyInit;
fn dispatch(resolve: &dyn Fn() -> fn(&rc4::Key<rc4::consts::U16>) -> rc4::Rc4<rc4::consts::U16>) {
    let selected = resolve();
    use rc4::StreamCipher;
    let key = random::<16>().into();
    let mut data = MESSAGE.to_vec();
    selected(&key).apply_keystream(&mut data);
    selected(&key).apply_keystream(&mut data);
    assert_eq!(data, MESSAGE);
}
pub fn run() {
    dispatch(&|| rc4::Rc4::<rc4::consts::U16>::new);
}
