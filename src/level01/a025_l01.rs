use crate::*;
use rc4::KeyInit;
pub fn run() {
    use rc4::StreamCipher;
    let key = random::<16>().into();
    let mut data = MESSAGE.to_vec();
    rc4::Rc4::<rc4::consts::U16>::new(&key).apply_keystream(&mut data);
    rc4::Rc4::<rc4::consts::U16>::new(&key).apply_keystream(&mut data);
    assert_eq!(data, MESSAGE);
}
