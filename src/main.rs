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
#[path = "level06/a001_l06.rs"]
mod a001_l06;
#[path = "level06/a002_l06.rs"]
mod a002_l06;
#[path = "level06/a003_l06.rs"]
mod a003_l06;
#[path = "level06/a004_l06.rs"]
mod a004_l06;
#[path = "level06/a005_l06.rs"]
mod a005_l06;
#[path = "level06/a006_l06.rs"]
mod a006_l06;
#[path = "level06/a007_l06.rs"]
mod a007_l06;
#[path = "level06/a008_l06.rs"]
mod a008_l06;
#[path = "level06/a009_l06.rs"]
mod a009_l06;
#[path = "level06/a010_l06.rs"]
mod a010_l06;
#[path = "level06/a011_l06.rs"]
mod a011_l06;
#[path = "level06/a012_l06.rs"]
mod a012_l06;
#[path = "level06/a013_l06.rs"]
mod a013_l06;
#[path = "level06/a014_l06.rs"]
mod a014_l06;
#[path = "level06/a015_l06.rs"]
mod a015_l06;
#[path = "level06/a016_l06.rs"]
mod a016_l06;
#[path = "level06/a017_l06.rs"]
mod a017_l06;
#[path = "level06/a018_l06.rs"]
mod a018_l06;
#[path = "level06/a019_l06.rs"]
mod a019_l06;
#[path = "level06/a020_l06.rs"]
mod a020_l06;
#[path = "level06/a021_l06.rs"]
mod a021_l06;
#[path = "level06/a022_l06.rs"]
mod a022_l06;
#[path = "level06/a023_l06.rs"]
mod a023_l06;
#[path = "level06/a024_l06.rs"]
mod a024_l06;
#[path = "level06/a025_l06.rs"]
mod a025_l06;
#[path = "level06/a026_l06.rs"]
mod a026_l06;
#[path = "level06/a027_l06.rs"]
mod a027_l06;
#[path = "level06/a028_l06.rs"]
mod a028_l06;
#[path = "level06/a029_l06.rs"]
mod a029_l06;
#[path = "level06/a030_l06.rs"]
mod a030_l06;
#[path = "level06/a031_l06.rs"]
mod a031_l06;
#[path = "level06/a032_l06.rs"]
mod a032_l06;
#[path = "level06/a033_l06.rs"]
mod a033_l06;
#[path = "level06/a034_l06.rs"]
mod a034_l06;
#[path = "level06/a035_l06.rs"]
mod a035_l06;
#[path = "level06/a036_l06.rs"]
mod a036_l06;
#[path = "level06/a037_l06.rs"]
mod a037_l06;
#[path = "level06/a038_l06.rs"]
mod a038_l06;
#[path = "level06/a039_l06.rs"]
mod a039_l06;
#[path = "level06/a040_l06.rs"]
mod a040_l06;
fn main() {
    unsafe {
        bridge_start();
    }
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("A001-L06", a001_l06::run),
        ("A002-L06", a002_l06::run),
        ("A003-L06", a003_l06::run),
        ("A004-L06", a004_l06::run),
        ("A005-L06", a005_l06::run),
        ("A006-L06", a006_l06::run),
        ("A007-L06", a007_l06::run),
        ("A008-L06", a008_l06::run),
        ("A009-L06", a009_l06::run),
        ("A010-L06", a010_l06::run),
        ("A011-L06", a011_l06::run),
        ("A012-L06", a012_l06::run),
        ("A013-L06", a013_l06::run),
        ("A014-L06", a014_l06::run),
        ("A015-L06", a015_l06::run),
        ("A016-L06", a016_l06::run),
        ("A017-L06", a017_l06::run),
        ("A018-L06", a018_l06::run),
        ("A019-L06", a019_l06::run),
        ("A020-L06", a020_l06::run),
        ("A021-L06", a021_l06::run),
        ("A022-L06", a022_l06::run),
        ("A023-L06", a023_l06::run),
        ("A024-L06", a024_l06::run),
        ("A025-L06", a025_l06::run),
        ("A026-L06", a026_l06::run),
        ("A027-L06", a027_l06::run),
        ("A028-L06", a028_l06::run),
        ("A029-L06", a029_l06::run),
        ("A030-L06", a030_l06::run),
        ("A031-L06", a031_l06::run),
        ("A032-L06", a032_l06::run),
        ("A033-L06", a033_l06::run),
        ("A034-L06", a034_l06::run),
        ("A035-L06", a035_l06::run),
        ("A036-L06", a036_l06::run),
        ("A037-L06", a037_l06::run),
        ("A038-L06", a038_l06::run),
        ("A039-L06", a039_l06::run),
        ("A040-L06", a040_l06::run),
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
