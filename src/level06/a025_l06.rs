use crate::*;
#[path = "a025_l06_source.rs"]
mod source;
pub fn run() {
    use rc4::StreamCipher;
    let key = random::<16>().into();
    let mut data = MESSAGE.to_vec();
    source::select()(&key).apply_keystream(&mut data);
    source::select()(&key).apply_keystream(&mut data);
    assert_eq!(data, MESSAGE);
}
