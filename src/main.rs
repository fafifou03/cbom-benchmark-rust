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
#[path = "level08/a001_l08.rs"]
mod a001_l08;
#[path = "level08/a002_l08.rs"]
mod a002_l08;
#[path = "level08/a003_l08.rs"]
mod a003_l08;
#[path = "level08/a004_l08.rs"]
mod a004_l08;
#[path = "level08/a005_l08.rs"]
mod a005_l08;
#[path = "level08/a006_l08.rs"]
mod a006_l08;
#[path = "level08/a007_l08.rs"]
mod a007_l08;
#[path = "level08/a008_l08.rs"]
mod a008_l08;
#[path = "level08/a009_l08.rs"]
mod a009_l08;
#[path = "level08/a010_l08.rs"]
mod a010_l08;
#[path = "level08/a011_l08.rs"]
mod a011_l08;
#[path = "level08/a012_l08.rs"]
mod a012_l08;
#[path = "level08/a013_l08.rs"]
mod a013_l08;
#[path = "level08/a014_l08.rs"]
mod a014_l08;
#[path = "level08/a015_l08.rs"]
mod a015_l08;
#[path = "level08/a016_l08.rs"]
mod a016_l08;
#[path = "level08/a017_l08.rs"]
mod a017_l08;
#[path = "level08/a018_l08.rs"]
mod a018_l08;
#[path = "level08/a019_l08.rs"]
mod a019_l08;
#[path = "level08/a020_l08.rs"]
mod a020_l08;
#[path = "level08/a021_l08.rs"]
mod a021_l08;
#[path = "level08/a022_l08.rs"]
mod a022_l08;
#[path = "level08/a023_l08.rs"]
mod a023_l08;
#[path = "level08/a024_l08.rs"]
mod a024_l08;
#[path = "level08/a025_l08.rs"]
mod a025_l08;
#[path = "level08/a026_l08.rs"]
mod a026_l08;
#[path = "level08/a027_l08.rs"]
mod a027_l08;
#[path = "level08/a028_l08.rs"]
mod a028_l08;
#[path = "level08/a029_l08.rs"]
mod a029_l08;
#[path = "level08/a030_l08.rs"]
mod a030_l08;
#[path = "level08/a031_l08.rs"]
mod a031_l08;
#[path = "level08/a032_l08.rs"]
mod a032_l08;
#[path = "level08/a033_l08.rs"]
mod a033_l08;
#[path = "level08/a034_l08.rs"]
mod a034_l08;
#[path = "level08/a035_l08.rs"]
mod a035_l08;
#[path = "level08/a036_l08.rs"]
mod a036_l08;
#[path = "level08/a037_l08.rs"]
mod a037_l08;
#[path = "level08/a038_l08.rs"]
mod a038_l08;
#[path = "level08/a039_l08.rs"]
mod a039_l08;
#[path = "level08/a040_l08.rs"]
mod a040_l08;
fn main() {
    unsafe {
        bridge_start();
    }
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("A001-L08", a001_l08::run),
        ("A002-L08", a002_l08::run),
        ("A003-L08", a003_l08::run),
        ("A004-L08", a004_l08::run),
        ("A005-L08", a005_l08::run),
        ("A006-L08", a006_l08::run),
        ("A007-L08", a007_l08::run),
        ("A008-L08", a008_l08::run),
        ("A009-L08", a009_l08::run),
        ("A010-L08", a010_l08::run),
        ("A011-L08", a011_l08::run),
        ("A012-L08", a012_l08::run),
        ("A013-L08", a013_l08::run),
        ("A014-L08", a014_l08::run),
        ("A015-L08", a015_l08::run),
        ("A016-L08", a016_l08::run),
        ("A017-L08", a017_l08::run),
        ("A018-L08", a018_l08::run),
        ("A019-L08", a019_l08::run),
        ("A020-L08", a020_l08::run),
        ("A021-L08", a021_l08::run),
        ("A022-L08", a022_l08::run),
        ("A023-L08", a023_l08::run),
        ("A024-L08", a024_l08::run),
        ("A025-L08", a025_l08::run),
        ("A026-L08", a026_l08::run),
        ("A027-L08", a027_l08::run),
        ("A028-L08", a028_l08::run),
        ("A029-L08", a029_l08::run),
        ("A030-L08", a030_l08::run),
        ("A031-L08", a031_l08::run),
        ("A032-L08", a032_l08::run),
        ("A033-L08", a033_l08::run),
        ("A034-L08", a034_l08::run),
        ("A035-L08", a035_l08::run),
        ("A036-L08", a036_l08::run),
        ("A037-L08", a037_l08::run),
        ("A038-L08", a038_l08::run),
        ("A039-L08", a039_l08::run),
        ("A040-L08", a040_l08::run),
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
