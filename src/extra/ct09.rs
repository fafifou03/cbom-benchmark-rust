use crate::*;
type Padding = aes::cipher::block_padding::Pkcs7;
pub fn run() {
    use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
    let key = random::<16>();
    let iv = random::<16>();
    let sealed = cbc::Encryptor::<aes::Aes128>::new(&key.into(), &iv.into())
        .encrypt_padded_vec_mut::<Padding>(MESSAGE);
    let clear = cbc::Decryptor::<aes::Aes128>::new(&key.into(), &iv.into())
        .decrypt_padded_vec_mut::<Padding>(&sealed)
        .unwrap();
    assert_eq!(clear, MESSAGE);
}
