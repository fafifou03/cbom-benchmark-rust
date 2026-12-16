use crate::*;
use rc4::KeyInit;
pub fn run() {
    let registry: [(
        u16,
        fn(&rc4::Key<rc4::consts::U16>) -> rc4::Rc4<rc4::consts::U16>,
    ); 1] = [(1, rc4::Rc4::<rc4::consts::U16>::new)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    use rc4::StreamCipher;
    let key = random::<16>().into();
    let mut data = MESSAGE.to_vec();
    selected(&key).apply_keystream(&mut data);
    selected(&key).apply_keystream(&mut data);
    assert_eq!(data, MESSAGE);
}
