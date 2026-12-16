const MESSAGE: &[u8] = b"abc";
const CHANGED: &[u8] = b"abd";

fn random<const N: usize>() -> [u8; N] {
    let mut data = [0; N];
    getrandom::getrandom(&mut data).unwrap();
    data
}

fn block<C>()
where
    C: aes::cipher::BlockCipher
        + aes::cipher::BlockEncrypt
        + aes::cipher::BlockDecrypt
        + aes::cipher::KeyInit,
{
    use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
    let mut key = vec![0; C::key_size()];
    let mut iv = vec![0; C::block_size()];
    getrandom::getrandom(&mut key).unwrap();
    getrandom::getrandom(&mut iv).unwrap();
    let enc = cbc::Encryptor::<C>::new_from_slices(&key, &iv).unwrap();
    let sealed = enc.encrypt_padded_vec_mut::<Pkcs7>(MESSAGE);
    let dec = cbc::Decryptor::<C>::new_from_slices(&key, &iv).unwrap();
    assert_eq!(
        dec.decrypt_padded_vec_mut::<Pkcs7>(&sealed).unwrap(),
        MESSAGE
    );
}

fn authenticated<A>()
where
    A: aes_gcm::aead::Aead + aes_gcm::KeyInit,
{
    let key = random::<32>();
    let iv = random::<12>();
    let cipher = A::new_from_slice(&key).unwrap();
    let nonce = aes_gcm::aead::Nonce::<A>::from_slice(&iv);
    let mut sealed = cipher.encrypt(nonce, MESSAGE).unwrap();
    assert_eq!(sealed.len(), MESSAGE.len() + 16);
    assert_eq!(cipher.decrypt(nonce, sealed.as_ref()).unwrap(), MESSAGE);
    *sealed.last_mut().unwrap() ^= 1;
    assert!(cipher.decrypt(nonce, sealed.as_ref()).is_err());
}

fn digest<D: sha2::Digest>(data: &[u8]) -> Vec<u8> {
    D::digest(data).to_vec()
}
#[link(name = "bridge")]
extern "C" {
    pub fn bridge_start();
    pub fn bridge_group(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_kem(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_op003(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_op004(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_op015(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_sign(input: *const std::ffi::c_char) -> i32;
}
#[path = "level01/a001_l01.rs"]
mod a001_l01;
#[path = "level01/a002_l01.rs"]
mod a002_l01;
#[path = "level01/a003_l01.rs"]
mod a003_l01;
#[path = "level01/a004_l01.rs"]
mod a004_l01;
#[path = "level01/a005_l01.rs"]
mod a005_l01;
#[path = "level01/a006_l01.rs"]
mod a006_l01;
#[path = "level01/a007_l01.rs"]
mod a007_l01;
#[path = "level01/a008_l01.rs"]
mod a008_l01;
#[path = "level01/a009_l01.rs"]
mod a009_l01;
#[path = "level01/a010_l01.rs"]
mod a010_l01;
#[path = "level01/a011_l01.rs"]
mod a011_l01;
#[path = "level01/a012_l01.rs"]
mod a012_l01;
#[path = "level01/a013_l01.rs"]
mod a013_l01;
#[path = "level01/a014_l01.rs"]
mod a014_l01;
#[path = "level01/a015_l01.rs"]
mod a015_l01;
#[path = "level01/a016_l01.rs"]
mod a016_l01;
#[path = "level01/a017_l01.rs"]
mod a017_l01;
#[path = "level01/a018_l01.rs"]
mod a018_l01;
#[path = "level01/a019_l01.rs"]
mod a019_l01;
#[path = "level01/a020_l01.rs"]
mod a020_l01;
#[path = "level01/a021_l01.rs"]
mod a021_l01;
#[path = "level01/a022_l01.rs"]
mod a022_l01;
#[path = "level01/a023_l01.rs"]
mod a023_l01;
#[path = "level01/a024_l01.rs"]
mod a024_l01;
#[path = "level01/a025_l01.rs"]
mod a025_l01;
#[path = "level01/a026_l01.rs"]
mod a026_l01;
#[path = "level01/a027_l01.rs"]
mod a027_l01;
#[path = "level01/a028_l01.rs"]
mod a028_l01;
#[path = "level01/a029_l01.rs"]
mod a029_l01;
#[path = "level01/a030_l01.rs"]
mod a030_l01;
#[path = "level01/a031_l01.rs"]
mod a031_l01;
#[path = "level01/a032_l01.rs"]
mod a032_l01;
#[path = "level01/a033_l01.rs"]
mod a033_l01;
#[path = "level01/a034_l01.rs"]
mod a034_l01;
#[path = "level01/a035_l01.rs"]
mod a035_l01;
#[path = "level01/a036_l01.rs"]
mod a036_l01;
#[path = "level01/a037_l01.rs"]
mod a037_l01;
#[path = "level01/a038_l01.rs"]
mod a038_l01;
#[path = "level01/a039_l01.rs"]
mod a039_l01;
#[path = "level01/a040_l01.rs"]
mod a040_l01;
fn main() {
    unsafe {
        bridge_start();
    }
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("A001-L01", a001_l01::run),
        ("A002-L01", a002_l01::run),
        ("A003-L01", a003_l01::run),
        ("A004-L01", a004_l01::run),
        ("A005-L01", a005_l01::run),
        ("A006-L01", a006_l01::run),
        ("A007-L01", a007_l01::run),
        ("A008-L01", a008_l01::run),
        ("A009-L01", a009_l01::run),
        ("A010-L01", a010_l01::run),
        ("A011-L01", a011_l01::run),
        ("A012-L01", a012_l01::run),
        ("A013-L01", a013_l01::run),
        ("A014-L01", a014_l01::run),
        ("A015-L01", a015_l01::run),
        ("A016-L01", a016_l01::run),
        ("A017-L01", a017_l01::run),
        ("A018-L01", a018_l01::run),
        ("A019-L01", a019_l01::run),
        ("A020-L01", a020_l01::run),
        ("A021-L01", a021_l01::run),
        ("A022-L01", a022_l01::run),
        ("A023-L01", a023_l01::run),
        ("A024-L01", a024_l01::run),
        ("A025-L01", a025_l01::run),
        ("A026-L01", a026_l01::run),
        ("A027-L01", a027_l01::run),
        ("A028-L01", a028_l01::run),
        ("A029-L01", a029_l01::run),
        ("A030-L01", a030_l01::run),
        ("A031-L01", a031_l01::run),
        ("A032-L01", a032_l01::run),
        ("A033-L01", a033_l01::run),
        ("A034-L01", a034_l01::run),
        ("A035-L01", a035_l01::run),
        ("A036-L01", a036_l01::run),
        ("A037-L01", a037_l01::run),
        ("A038-L01", a038_l01::run),
        ("A039-L01", a039_l01::run),
        ("A040-L01", a040_l01::run),
    ];
    let mut found = false;
    for &(id, run) in suite {
        if selected.as_ref().is_some_and(|s| s != id) {
            continue;
        }
        run();
        println!("PASS {}", id);
        found = true;
    }
    assert!(found, "Unknown case ID");
}
