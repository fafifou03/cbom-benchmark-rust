use crate::*;
type Mode = cbc::Encryptor<aes::Aes128>;
pub fn run() {
    use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
    let key = random::<16>();
    let iv = random::<16>();
    let sealed = Mode::new(&key.into(), &iv.into())
        .encrypt_padded_vec_mut::<aes::cipher::block_padding::Pkcs7>(MESSAGE);
    let clear = cbc::Decryptor::<aes::Aes128>::new(&key.into(), &iv.into())
        .decrypt_padded_vec_mut::<aes::cipher::block_padding::Pkcs7>(&sealed)
        .unwrap();
    assert_eq!(clear, MESSAGE);
}
