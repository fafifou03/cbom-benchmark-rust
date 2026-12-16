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
#[path = "level07/a001_l07.rs"]
mod a001_l07;
#[path = "level07/a002_l07.rs"]
mod a002_l07;
#[path = "level07/a003_l07.rs"]
mod a003_l07;
#[path = "level07/a004_l07.rs"]
mod a004_l07;
#[path = "level07/a005_l07.rs"]
mod a005_l07;
#[path = "level07/a006_l07.rs"]
mod a006_l07;
#[path = "level07/a007_l07.rs"]
mod a007_l07;
#[path = "level07/a008_l07.rs"]
mod a008_l07;
#[path = "level07/a009_l07.rs"]
mod a009_l07;
#[path = "level07/a010_l07.rs"]
mod a010_l07;
#[path = "level07/a011_l07.rs"]
mod a011_l07;
#[path = "level07/a012_l07.rs"]
mod a012_l07;
#[path = "level07/a013_l07.rs"]
mod a013_l07;
#[path = "level07/a014_l07.rs"]
mod a014_l07;
#[path = "level07/a015_l07.rs"]
mod a015_l07;
#[path = "level07/a016_l07.rs"]
mod a016_l07;
#[path = "level07/a017_l07.rs"]
mod a017_l07;
#[path = "level07/a018_l07.rs"]
mod a018_l07;
#[path = "level07/a019_l07.rs"]
mod a019_l07;
#[path = "level07/a020_l07.rs"]
mod a020_l07;
#[path = "level07/a021_l07.rs"]
mod a021_l07;
#[path = "level07/a022_l07.rs"]
mod a022_l07;
#[path = "level07/a023_l07.rs"]
mod a023_l07;
#[path = "level07/a024_l07.rs"]
mod a024_l07;
#[path = "level07/a025_l07.rs"]
mod a025_l07;
#[path = "level07/a026_l07.rs"]
mod a026_l07;
#[path = "level07/a027_l07.rs"]
mod a027_l07;
#[path = "level07/a028_l07.rs"]
mod a028_l07;
#[path = "level07/a029_l07.rs"]
mod a029_l07;
#[path = "level07/a030_l07.rs"]
mod a030_l07;
#[path = "level07/a031_l07.rs"]
mod a031_l07;
#[path = "level07/a032_l07.rs"]
mod a032_l07;
#[path = "level07/a033_l07.rs"]
mod a033_l07;
#[path = "level07/a034_l07.rs"]
mod a034_l07;
#[path = "level07/a035_l07.rs"]
mod a035_l07;
#[path = "level07/a036_l07.rs"]
mod a036_l07;
#[path = "level07/a037_l07.rs"]
mod a037_l07;
#[path = "level07/a038_l07.rs"]
mod a038_l07;
#[path = "level07/a039_l07.rs"]
mod a039_l07;
#[path = "level07/a040_l07.rs"]
mod a040_l07;
fn main() {
    unsafe {
        bridge_start();
    }
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("A001-L07", a001_l07::run),
        ("A002-L07", a002_l07::run),
        ("A003-L07", a003_l07::run),
        ("A004-L07", a004_l07::run),
        ("A005-L07", a005_l07::run),
        ("A006-L07", a006_l07::run),
        ("A007-L07", a007_l07::run),
        ("A008-L07", a008_l07::run),
        ("A009-L07", a009_l07::run),
        ("A010-L07", a010_l07::run),
        ("A011-L07", a011_l07::run),
        ("A012-L07", a012_l07::run),
        ("A013-L07", a013_l07::run),
        ("A014-L07", a014_l07::run),
        ("A015-L07", a015_l07::run),
        ("A016-L07", a016_l07::run),
        ("A017-L07", a017_l07::run),
        ("A018-L07", a018_l07::run),
        ("A019-L07", a019_l07::run),
        ("A020-L07", a020_l07::run),
        ("A021-L07", a021_l07::run),
        ("A022-L07", a022_l07::run),
        ("A023-L07", a023_l07::run),
        ("A024-L07", a024_l07::run),
        ("A025-L07", a025_l07::run),
        ("A026-L07", a026_l07::run),
        ("A027-L07", a027_l07::run),
        ("A028-L07", a028_l07::run),
        ("A029-L07", a029_l07::run),
        ("A030-L07", a030_l07::run),
        ("A031-L07", a031_l07::run),
        ("A032-L07", a032_l07::run),
        ("A033-L07", a033_l07::run),
        ("A034-L07", a034_l07::run),
        ("A035-L07", a035_l07::run),
        ("A036-L07", a036_l07::run),
        ("A037-L07", a037_l07::run),
        ("A038-L07", a038_l07::run),
        ("A039-L07", a039_l07::run),
        ("A040-L07", a040_l07::run),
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
