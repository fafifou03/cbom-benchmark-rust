use crate::*;
const KEY_BYTES: usize = 16;
pub fn run() {
    use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
    let key = random::<KEY_BYTES>();
    let iv = random::<16>();
    let sealed = cbc::Encryptor::<aes::Aes128>::new(&key.into(), &iv.into())
        .encrypt_padded_vec_mut::<aes::cipher::block_padding::Pkcs7>(MESSAGE);
    let clear = cbc::Decryptor::<aes::Aes128>::new(&key.into(), &iv.into())
        .decrypt_padded_vec_mut::<aes::cipher::block_padding::Pkcs7>(&sealed)
        .unwrap();
    assert_eq!(clear, MESSAGE);
}
