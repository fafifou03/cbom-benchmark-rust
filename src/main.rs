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
#[path = "level02/a001_l02.rs"]
mod a001_l02;
#[path = "level02/a002_l02.rs"]
mod a002_l02;
#[path = "level02/a003_l02.rs"]
mod a003_l02;
#[path = "level02/a004_l02.rs"]
mod a004_l02;
#[path = "level02/a005_l02.rs"]
mod a005_l02;
#[path = "level02/a006_l02.rs"]
mod a006_l02;
#[path = "level02/a007_l02.rs"]
mod a007_l02;
#[path = "level02/a008_l02.rs"]
mod a008_l02;
#[path = "level02/a009_l02.rs"]
mod a009_l02;
#[path = "level02/a010_l02.rs"]
mod a010_l02;
#[path = "level02/a011_l02.rs"]
mod a011_l02;
#[path = "level02/a012_l02.rs"]
mod a012_l02;
#[path = "level02/a013_l02.rs"]
mod a013_l02;
#[path = "level02/a014_l02.rs"]
mod a014_l02;
#[path = "level02/a015_l02.rs"]
mod a015_l02;
#[path = "level02/a016_l02.rs"]
mod a016_l02;
#[path = "level02/a017_l02.rs"]
mod a017_l02;
#[path = "level02/a018_l02.rs"]
mod a018_l02;
#[path = "level02/a019_l02.rs"]
mod a019_l02;
#[path = "level02/a020_l02.rs"]
mod a020_l02;
#[path = "level02/a021_l02.rs"]
mod a021_l02;
#[path = "level02/a022_l02.rs"]
mod a022_l02;
#[path = "level02/a023_l02.rs"]
mod a023_l02;
#[path = "level02/a024_l02.rs"]
mod a024_l02;
#[path = "level02/a025_l02.rs"]
mod a025_l02;
#[path = "level02/a026_l02.rs"]
mod a026_l02;
#[path = "level02/a027_l02.rs"]
mod a027_l02;
#[path = "level02/a028_l02.rs"]
mod a028_l02;
#[path = "level02/a029_l02.rs"]
mod a029_l02;
#[path = "level02/a030_l02.rs"]
mod a030_l02;
#[path = "level02/a031_l02.rs"]
mod a031_l02;
#[path = "level02/a032_l02.rs"]
mod a032_l02;
#[path = "level02/a033_l02.rs"]
mod a033_l02;
#[path = "level02/a034_l02.rs"]
mod a034_l02;
#[path = "level02/a035_l02.rs"]
mod a035_l02;
#[path = "level02/a036_l02.rs"]
mod a036_l02;
#[path = "level02/a037_l02.rs"]
mod a037_l02;
#[path = "level02/a038_l02.rs"]
mod a038_l02;
#[path = "level02/a039_l02.rs"]
mod a039_l02;
#[path = "level02/a040_l02.rs"]
mod a040_l02;
fn main() {
    unsafe {
        bridge_start();
    }
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("A001-L02", a001_l02::run),
        ("A002-L02", a002_l02::run),
        ("A003-L02", a003_l02::run),
        ("A004-L02", a004_l02::run),
        ("A005-L02", a005_l02::run),
        ("A006-L02", a006_l02::run),
        ("A007-L02", a007_l02::run),
        ("A008-L02", a008_l02::run),
        ("A009-L02", a009_l02::run),
        ("A010-L02", a010_l02::run),
        ("A011-L02", a011_l02::run),
        ("A012-L02", a012_l02::run),
        ("A013-L02", a013_l02::run),
        ("A014-L02", a014_l02::run),
        ("A015-L02", a015_l02::run),
        ("A016-L02", a016_l02::run),
        ("A017-L02", a017_l02::run),
        ("A018-L02", a018_l02::run),
        ("A019-L02", a019_l02::run),
        ("A020-L02", a020_l02::run),
        ("A021-L02", a021_l02::run),
        ("A022-L02", a022_l02::run),
        ("A023-L02", a023_l02::run),
        ("A024-L02", a024_l02::run),
        ("A025-L02", a025_l02::run),
        ("A026-L02", a026_l02::run),
        ("A027-L02", a027_l02::run),
        ("A028-L02", a028_l02::run),
        ("A029-L02", a029_l02::run),
        ("A030-L02", a030_l02::run),
        ("A031-L02", a031_l02::run),
        ("A032-L02", a032_l02::run),
        ("A033-L02", a033_l02::run),
        ("A034-L02", a034_l02::run),
        ("A035-L02", a035_l02::run),
        ("A036-L02", a036_l02::run),
        ("A037-L02", a037_l02::run),
        ("A038-L02", a038_l02::run),
        ("A039-L02", a039_l02::run),
        ("A040-L02", a040_l02::run),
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
