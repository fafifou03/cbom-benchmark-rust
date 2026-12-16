use crate::*;
use rc4::KeyInit;
pub fn run() {
    let value = std::fs::read_to_string("config/a025_l07.txt").unwrap();
    let selected: fn(&rc4::Key<rc4::consts::U16>) -> rc4::Rc4<rc4::consts::U16> =
        match value.trim().parse::<usize>().unwrap() {
            128 => rc4::Rc4::<rc4::consts::U16>::new,
            _ => panic!("Unsupported width"),
        };
    use rc4::StreamCipher;
    let key = random::<16>().into();
    let mut data = MESSAGE.to_vec();
    selected(&key).apply_keystream(&mut data);
    selected(&key).apply_keystream(&mut data);
    assert_eq!(data, MESSAGE);
}
