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
#[path = "level05/a001_l05.rs"]
mod a001_l05;
#[path = "level05/a002_l05.rs"]
mod a002_l05;
#[path = "level05/a003_l05.rs"]
mod a003_l05;
#[path = "level05/a004_l05.rs"]
mod a004_l05;
#[path = "level05/a005_l05.rs"]
mod a005_l05;
#[path = "level05/a006_l05.rs"]
mod a006_l05;
#[path = "level05/a007_l05.rs"]
mod a007_l05;
#[path = "level05/a008_l05.rs"]
mod a008_l05;
#[path = "level05/a009_l05.rs"]
mod a009_l05;
#[path = "level05/a010_l05.rs"]
mod a010_l05;
#[path = "level05/a011_l05.rs"]
mod a011_l05;
#[path = "level05/a012_l05.rs"]
mod a012_l05;
#[path = "level05/a013_l05.rs"]
mod a013_l05;
#[path = "level05/a014_l05.rs"]
mod a014_l05;
#[path = "level05/a015_l05.rs"]
mod a015_l05;
#[path = "level05/a016_l05.rs"]
mod a016_l05;
#[path = "level05/a017_l05.rs"]
mod a017_l05;
#[path = "level05/a018_l05.rs"]
mod a018_l05;
#[path = "level05/a019_l05.rs"]
mod a019_l05;
#[path = "level05/a020_l05.rs"]
mod a020_l05;
#[path = "level05/a021_l05.rs"]
mod a021_l05;
#[path = "level05/a022_l05.rs"]
mod a022_l05;
#[path = "level05/a023_l05.rs"]
mod a023_l05;
#[path = "level05/a024_l05.rs"]
mod a024_l05;
#[path = "level05/a025_l05.rs"]
mod a025_l05;
#[path = "level05/a026_l05.rs"]
mod a026_l05;
#[path = "level05/a027_l05.rs"]
mod a027_l05;
#[path = "level05/a028_l05.rs"]
mod a028_l05;
#[path = "level05/a029_l05.rs"]
mod a029_l05;
#[path = "level05/a030_l05.rs"]
mod a030_l05;
#[path = "level05/a031_l05.rs"]
mod a031_l05;
#[path = "level05/a032_l05.rs"]
mod a032_l05;
#[path = "level05/a033_l05.rs"]
mod a033_l05;
#[path = "level05/a034_l05.rs"]
mod a034_l05;
#[path = "level05/a035_l05.rs"]
mod a035_l05;
#[path = "level05/a036_l05.rs"]
mod a036_l05;
#[path = "level05/a037_l05.rs"]
mod a037_l05;
#[path = "level05/a038_l05.rs"]
mod a038_l05;
#[path = "level05/a039_l05.rs"]
mod a039_l05;
#[path = "level05/a040_l05.rs"]
mod a040_l05;
fn main() {
    unsafe {
        bridge_start();
    }
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("A001-L05", a001_l05::run),
        ("A002-L05", a002_l05::run),
        ("A003-L05", a003_l05::run),
        ("A004-L05", a004_l05::run),
        ("A005-L05", a005_l05::run),
        ("A006-L05", a006_l05::run),
        ("A007-L05", a007_l05::run),
        ("A008-L05", a008_l05::run),
        ("A009-L05", a009_l05::run),
        ("A010-L05", a010_l05::run),
        ("A011-L05", a011_l05::run),
        ("A012-L05", a012_l05::run),
        ("A013-L05", a013_l05::run),
        ("A014-L05", a014_l05::run),
        ("A015-L05", a015_l05::run),
        ("A016-L05", a016_l05::run),
        ("A017-L05", a017_l05::run),
        ("A018-L05", a018_l05::run),
        ("A019-L05", a019_l05::run),
        ("A020-L05", a020_l05::run),
        ("A021-L05", a021_l05::run),
        ("A022-L05", a022_l05::run),
        ("A023-L05", a023_l05::run),
        ("A024-L05", a024_l05::run),
        ("A025-L05", a025_l05::run),
        ("A026-L05", a026_l05::run),
        ("A027-L05", a027_l05::run),
        ("A028-L05", a028_l05::run),
        ("A029-L05", a029_l05::run),
        ("A030-L05", a030_l05::run),
        ("A031-L05", a031_l05::run),
        ("A032-L05", a032_l05::run),
        ("A033-L05", a033_l05::run),
        ("A034-L05", a034_l05::run),
        ("A035-L05", a035_l05::run),
        ("A036-L05", a036_l05::run),
        ("A037-L05", a037_l05::run),
        ("A038-L05", a038_l05::run),
        ("A039-L05", a039_l05::run),
        ("A040-L05", a040_l05::run),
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
