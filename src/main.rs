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
    pub fn bridge_reference() -> i32;
    pub fn bridge_component() -> i32;
    pub fn bridge_compare() -> i32;

    pub fn bridge_group(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_kem(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_op003(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_op004(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_op015(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_sign(input: *const std::ffi::c_char) -> i32;
}
#[path = "level01/a001_l01.rs"]
mod a001_l01;
#[path = "level02/a001_l02.rs"]
mod a001_l02;
#[path = "level03/a001_l03.rs"]
mod a001_l03;
#[path = "level04/a001_l04.rs"]
mod a001_l04;
#[path = "level05/a001_l05.rs"]
mod a001_l05;
#[path = "level06/a001_l06.rs"]
mod a001_l06;
#[path = "level07/a001_l07.rs"]
mod a001_l07;
#[path = "level08/a001_l08.rs"]
mod a001_l08;
#[path = "level01/a002_l01.rs"]
mod a002_l01;
#[path = "level02/a002_l02.rs"]
mod a002_l02;
#[path = "level03/a002_l03.rs"]
mod a002_l03;
#[path = "level04/a002_l04.rs"]
mod a002_l04;
#[path = "level05/a002_l05.rs"]
mod a002_l05;
#[path = "level06/a002_l06.rs"]
mod a002_l06;
#[path = "level07/a002_l07.rs"]
mod a002_l07;
#[path = "level08/a002_l08.rs"]
mod a002_l08;
#[path = "level01/a003_l01.rs"]
mod a003_l01;
#[path = "level02/a003_l02.rs"]
mod a003_l02;
#[path = "level03/a003_l03.rs"]
mod a003_l03;
#[path = "level04/a003_l04.rs"]
mod a003_l04;
#[path = "level05/a003_l05.rs"]
mod a003_l05;
#[path = "level06/a003_l06.rs"]
mod a003_l06;
#[path = "level07/a003_l07.rs"]
mod a003_l07;
#[path = "level08/a003_l08.rs"]
mod a003_l08;
#[path = "level01/a004_l01.rs"]
mod a004_l01;
#[path = "level02/a004_l02.rs"]
mod a004_l02;
#[path = "level03/a004_l03.rs"]
mod a004_l03;
#[path = "level04/a004_l04.rs"]
mod a004_l04;
#[path = "level05/a004_l05.rs"]
mod a004_l05;
#[path = "level06/a004_l06.rs"]
mod a004_l06;
#[path = "level07/a004_l07.rs"]
mod a004_l07;
#[path = "level08/a004_l08.rs"]
mod a004_l08;
#[path = "level01/a005_l01.rs"]
mod a005_l01;
#[path = "level02/a005_l02.rs"]
mod a005_l02;
#[path = "level03/a005_l03.rs"]
mod a005_l03;
#[path = "level04/a005_l04.rs"]
mod a005_l04;
#[path = "level05/a005_l05.rs"]
mod a005_l05;
#[path = "level06/a005_l06.rs"]
mod a005_l06;
#[path = "level07/a005_l07.rs"]
mod a005_l07;
#[path = "level08/a005_l08.rs"]
mod a005_l08;
#[path = "level01/a006_l01.rs"]
mod a006_l01;
#[path = "level02/a006_l02.rs"]
mod a006_l02;
#[path = "level03/a006_l03.rs"]
mod a006_l03;
#[path = "level04/a006_l04.rs"]
mod a006_l04;
#[path = "level05/a006_l05.rs"]
mod a006_l05;
#[path = "level06/a006_l06.rs"]
mod a006_l06;
#[path = "level07/a006_l07.rs"]
mod a006_l07;
#[path = "level08/a006_l08.rs"]
mod a006_l08;
#[path = "level01/a007_l01.rs"]
mod a007_l01;
#[path = "level02/a007_l02.rs"]
mod a007_l02;
#[path = "level03/a007_l03.rs"]
mod a007_l03;
#[path = "level04/a007_l04.rs"]
mod a007_l04;
#[path = "level05/a007_l05.rs"]
mod a007_l05;
#[path = "level06/a007_l06.rs"]
mod a007_l06;
#[path = "level07/a007_l07.rs"]
mod a007_l07;
#[path = "level08/a007_l08.rs"]
mod a007_l08;
#[path = "level01/a008_l01.rs"]
mod a008_l01;
#[path = "level02/a008_l02.rs"]
mod a008_l02;
#[path = "level03/a008_l03.rs"]
mod a008_l03;
#[path = "level04/a008_l04.rs"]
mod a008_l04;
#[path = "level05/a008_l05.rs"]
mod a008_l05;
#[path = "level06/a008_l06.rs"]
mod a008_l06;
#[path = "level07/a008_l07.rs"]
mod a008_l07;
#[path = "level08/a008_l08.rs"]
mod a008_l08;
#[path = "level01/a009_l01.rs"]
mod a009_l01;
#[path = "level02/a009_l02.rs"]
mod a009_l02;
#[path = "level03/a009_l03.rs"]
mod a009_l03;
#[path = "level04/a009_l04.rs"]
mod a009_l04;
#[path = "level05/a009_l05.rs"]
mod a009_l05;
#[path = "level06/a009_l06.rs"]
mod a009_l06;
#[path = "level07/a009_l07.rs"]
mod a009_l07;
#[path = "level08/a009_l08.rs"]
mod a009_l08;
#[path = "level01/a010_l01.rs"]
mod a010_l01;
#[path = "level02/a010_l02.rs"]
mod a010_l02;
#[path = "level03/a010_l03.rs"]
mod a010_l03;
#[path = "level04/a010_l04.rs"]
mod a010_l04;
#[path = "level05/a010_l05.rs"]
mod a010_l05;
#[path = "level06/a010_l06.rs"]
mod a010_l06;
#[path = "level07/a010_l07.rs"]
mod a010_l07;
#[path = "level08/a010_l08.rs"]
mod a010_l08;
#[path = "level01/a011_l01.rs"]
mod a011_l01;
#[path = "level02/a011_l02.rs"]
mod a011_l02;
#[path = "level03/a011_l03.rs"]
mod a011_l03;
#[path = "level04/a011_l04.rs"]
mod a011_l04;
#[path = "level05/a011_l05.rs"]
mod a011_l05;
#[path = "level06/a011_l06.rs"]
mod a011_l06;
#[path = "level07/a011_l07.rs"]
mod a011_l07;
#[path = "level08/a011_l08.rs"]
mod a011_l08;
#[path = "level01/a012_l01.rs"]
mod a012_l01;
#[path = "level02/a012_l02.rs"]
mod a012_l02;
#[path = "level03/a012_l03.rs"]
mod a012_l03;
#[path = "level04/a012_l04.rs"]
mod a012_l04;
#[path = "level05/a012_l05.rs"]
mod a012_l05;
#[path = "level06/a012_l06.rs"]
mod a012_l06;
#[path = "level07/a012_l07.rs"]
mod a012_l07;
#[path = "level08/a012_l08.rs"]
mod a012_l08;
#[path = "level01/a013_l01.rs"]
mod a013_l01;
#[path = "level02/a013_l02.rs"]
mod a013_l02;
#[path = "level03/a013_l03.rs"]
mod a013_l03;
#[path = "level04/a013_l04.rs"]
mod a013_l04;
#[path = "level05/a013_l05.rs"]
mod a013_l05;
#[path = "level06/a013_l06.rs"]
mod a013_l06;
#[path = "level07/a013_l07.rs"]
mod a013_l07;
#[path = "level08/a013_l08.rs"]
mod a013_l08;
#[path = "level01/a014_l01.rs"]
mod a014_l01;
#[path = "level02/a014_l02.rs"]
mod a014_l02;
#[path = "level03/a014_l03.rs"]
mod a014_l03;
#[path = "level04/a014_l04.rs"]
mod a014_l04;
#[path = "level05/a014_l05.rs"]
mod a014_l05;
#[path = "level06/a014_l06.rs"]
mod a014_l06;
#[path = "level07/a014_l07.rs"]
mod a014_l07;
#[path = "level08/a014_l08.rs"]
mod a014_l08;
#[path = "level01/a015_l01.rs"]
mod a015_l01;
#[path = "level02/a015_l02.rs"]
mod a015_l02;
#[path = "level03/a015_l03.rs"]
mod a015_l03;
#[path = "level04/a015_l04.rs"]
mod a015_l04;
#[path = "level05/a015_l05.rs"]
mod a015_l05;
#[path = "level06/a015_l06.rs"]
mod a015_l06;
#[path = "level07/a015_l07.rs"]
mod a015_l07;
#[path = "level08/a015_l08.rs"]
mod a015_l08;
#[path = "level01/a016_l01.rs"]
mod a016_l01;
#[path = "level02/a016_l02.rs"]
mod a016_l02;
#[path = "level03/a016_l03.rs"]
mod a016_l03;
#[path = "level04/a016_l04.rs"]
mod a016_l04;
#[path = "level05/a016_l05.rs"]
mod a016_l05;
#[path = "level06/a016_l06.rs"]
mod a016_l06;
#[path = "level07/a016_l07.rs"]
mod a016_l07;
#[path = "level08/a016_l08.rs"]
mod a016_l08;
#[path = "level01/a017_l01.rs"]
mod a017_l01;
#[path = "level02/a017_l02.rs"]
mod a017_l02;
#[path = "level03/a017_l03.rs"]
mod a017_l03;
#[path = "level04/a017_l04.rs"]
mod a017_l04;
#[path = "level05/a017_l05.rs"]
mod a017_l05;
#[path = "level06/a017_l06.rs"]
mod a017_l06;
#[path = "level07/a017_l07.rs"]
mod a017_l07;
#[path = "level08/a017_l08.rs"]
mod a017_l08;
#[path = "level01/a018_l01.rs"]
mod a018_l01;
#[path = "level02/a018_l02.rs"]
mod a018_l02;
#[path = "level03/a018_l03.rs"]
mod a018_l03;
#[path = "level04/a018_l04.rs"]
mod a018_l04;
#[path = "level05/a018_l05.rs"]
mod a018_l05;
#[path = "level06/a018_l06.rs"]
mod a018_l06;
#[path = "level07/a018_l07.rs"]
mod a018_l07;
#[path = "level08/a018_l08.rs"]
mod a018_l08;
#[path = "level01/a019_l01.rs"]
mod a019_l01;
#[path = "level02/a019_l02.rs"]
mod a019_l02;
#[path = "level03/a019_l03.rs"]
mod a019_l03;
#[path = "level04/a019_l04.rs"]
mod a019_l04;
#[path = "level05/a019_l05.rs"]
mod a019_l05;
#[path = "level06/a019_l06.rs"]
mod a019_l06;
#[path = "level07/a019_l07.rs"]
mod a019_l07;
#[path = "level08/a019_l08.rs"]
mod a019_l08;
#[path = "level01/a020_l01.rs"]
mod a020_l01;
#[path = "level02/a020_l02.rs"]
mod a020_l02;
#[path = "level03/a020_l03.rs"]
mod a020_l03;
#[path = "level04/a020_l04.rs"]
mod a020_l04;
#[path = "level05/a020_l05.rs"]
mod a020_l05;
#[path = "level06/a020_l06.rs"]
mod a020_l06;
#[path = "level07/a020_l07.rs"]
mod a020_l07;
#[path = "level08/a020_l08.rs"]
mod a020_l08;
#[path = "level01/a021_l01.rs"]
mod a021_l01;
#[path = "level02/a021_l02.rs"]
mod a021_l02;
#[path = "level03/a021_l03.rs"]
mod a021_l03;
#[path = "level04/a021_l04.rs"]
mod a021_l04;
#[path = "level05/a021_l05.rs"]
mod a021_l05;
#[path = "level06/a021_l06.rs"]
mod a021_l06;
#[path = "level07/a021_l07.rs"]
mod a021_l07;
#[path = "level08/a021_l08.rs"]
mod a021_l08;
#[path = "level01/a022_l01.rs"]
mod a022_l01;
#[path = "level02/a022_l02.rs"]
mod a022_l02;
#[path = "level03/a022_l03.rs"]
mod a022_l03;
#[path = "level04/a022_l04.rs"]
mod a022_l04;
#[path = "level05/a022_l05.rs"]
mod a022_l05;
#[path = "level06/a022_l06.rs"]
mod a022_l06;
#[path = "level07/a022_l07.rs"]
mod a022_l07;
#[path = "level08/a022_l08.rs"]
mod a022_l08;
#[path = "level01/a023_l01.rs"]
mod a023_l01;
#[path = "level02/a023_l02.rs"]
mod a023_l02;
#[path = "level03/a023_l03.rs"]
mod a023_l03;
#[path = "level04/a023_l04.rs"]
mod a023_l04;
#[path = "level05/a023_l05.rs"]
mod a023_l05;
#[path = "level06/a023_l06.rs"]
mod a023_l06;
#[path = "level07/a023_l07.rs"]
mod a023_l07;
#[path = "level08/a023_l08.rs"]
mod a023_l08;
#[path = "level01/a024_l01.rs"]
mod a024_l01;
#[path = "level02/a024_l02.rs"]
mod a024_l02;
#[path = "level03/a024_l03.rs"]
mod a024_l03;
#[path = "level04/a024_l04.rs"]
mod a024_l04;
#[path = "level05/a024_l05.rs"]
mod a024_l05;
#[path = "level06/a024_l06.rs"]
mod a024_l06;
#[path = "level07/a024_l07.rs"]
mod a024_l07;
#[path = "level08/a024_l08.rs"]
mod a024_l08;
#[path = "level01/a025_l01.rs"]
mod a025_l01;
#[path = "level02/a025_l02.rs"]
mod a025_l02;
#[path = "level03/a025_l03.rs"]
mod a025_l03;
#[path = "level04/a025_l04.rs"]
mod a025_l04;
#[path = "level05/a025_l05.rs"]
mod a025_l05;
#[path = "level06/a025_l06.rs"]
mod a025_l06;
#[path = "level07/a025_l07.rs"]
mod a025_l07;
#[path = "level08/a025_l08.rs"]
mod a025_l08;
#[path = "level01/a026_l01.rs"]
mod a026_l01;
#[path = "level02/a026_l02.rs"]
mod a026_l02;
#[path = "level03/a026_l03.rs"]
mod a026_l03;
#[path = "level04/a026_l04.rs"]
mod a026_l04;
#[path = "level05/a026_l05.rs"]
mod a026_l05;
#[path = "level06/a026_l06.rs"]
mod a026_l06;
#[path = "level07/a026_l07.rs"]
mod a026_l07;
#[path = "level08/a026_l08.rs"]
mod a026_l08;
#[path = "level01/a027_l01.rs"]
mod a027_l01;
#[path = "level02/a027_l02.rs"]
mod a027_l02;
#[path = "level03/a027_l03.rs"]
mod a027_l03;
#[path = "level04/a027_l04.rs"]
mod a027_l04;
#[path = "level05/a027_l05.rs"]
mod a027_l05;
#[path = "level06/a027_l06.rs"]
mod a027_l06;
#[path = "level07/a027_l07.rs"]
mod a027_l07;
#[path = "level08/a027_l08.rs"]
mod a027_l08;
#[path = "level01/a028_l01.rs"]
mod a028_l01;
#[path = "level02/a028_l02.rs"]
mod a028_l02;
#[path = "level03/a028_l03.rs"]
mod a028_l03;
#[path = "level04/a028_l04.rs"]
mod a028_l04;
#[path = "level05/a028_l05.rs"]
mod a028_l05;
#[path = "level06/a028_l06.rs"]
mod a028_l06;
#[path = "level07/a028_l07.rs"]
mod a028_l07;
#[path = "level08/a028_l08.rs"]
mod a028_l08;
#[path = "level01/a029_l01.rs"]
mod a029_l01;
#[path = "level02/a029_l02.rs"]
mod a029_l02;
#[path = "level03/a029_l03.rs"]
mod a029_l03;
#[path = "level04/a029_l04.rs"]
mod a029_l04;
#[path = "level05/a029_l05.rs"]
mod a029_l05;
#[path = "level06/a029_l06.rs"]
mod a029_l06;
#[path = "level07/a029_l07.rs"]
mod a029_l07;
#[path = "level08/a029_l08.rs"]
mod a029_l08;
#[path = "level01/a030_l01.rs"]
mod a030_l01;
#[path = "level02/a030_l02.rs"]
mod a030_l02;
#[path = "level03/a030_l03.rs"]
mod a030_l03;
#[path = "level04/a030_l04.rs"]
mod a030_l04;
#[path = "level05/a030_l05.rs"]
mod a030_l05;
#[path = "level06/a030_l06.rs"]
mod a030_l06;
#[path = "level07/a030_l07.rs"]
mod a030_l07;
#[path = "level08/a030_l08.rs"]
mod a030_l08;
#[path = "level01/a031_l01.rs"]
mod a031_l01;
#[path = "level02/a031_l02.rs"]
mod a031_l02;
#[path = "level03/a031_l03.rs"]
mod a031_l03;
#[path = "level04/a031_l04.rs"]
mod a031_l04;
#[path = "level05/a031_l05.rs"]
mod a031_l05;
#[path = "level06/a031_l06.rs"]
mod a031_l06;
#[path = "level07/a031_l07.rs"]
mod a031_l07;
#[path = "level08/a031_l08.rs"]
mod a031_l08;
#[path = "level01/a032_l01.rs"]
mod a032_l01;
#[path = "level02/a032_l02.rs"]
mod a032_l02;
#[path = "level03/a032_l03.rs"]
mod a032_l03;
#[path = "level04/a032_l04.rs"]
mod a032_l04;
#[path = "level05/a032_l05.rs"]
mod a032_l05;
#[path = "level06/a032_l06.rs"]
mod a032_l06;
#[path = "level07/a032_l07.rs"]
mod a032_l07;
#[path = "level08/a032_l08.rs"]
mod a032_l08;
#[path = "level01/a033_l01.rs"]
mod a033_l01;
#[path = "level02/a033_l02.rs"]
mod a033_l02;
#[path = "level03/a033_l03.rs"]
mod a033_l03;
#[path = "level04/a033_l04.rs"]
mod a033_l04;
#[path = "level05/a033_l05.rs"]
mod a033_l05;
#[path = "level06/a033_l06.rs"]
mod a033_l06;
#[path = "level07/a033_l07.rs"]
mod a033_l07;
#[path = "level08/a033_l08.rs"]
mod a033_l08;
#[path = "level01/a034_l01.rs"]
mod a034_l01;
#[path = "level02/a034_l02.rs"]
mod a034_l02;
#[path = "level03/a034_l03.rs"]
mod a034_l03;
#[path = "level04/a034_l04.rs"]
mod a034_l04;
#[path = "level05/a034_l05.rs"]
mod a034_l05;
#[path = "level06/a034_l06.rs"]
mod a034_l06;
#[path = "level07/a034_l07.rs"]
mod a034_l07;
#[path = "level08/a034_l08.rs"]
mod a034_l08;
#[path = "level01/a035_l01.rs"]
mod a035_l01;
#[path = "level02/a035_l02.rs"]
mod a035_l02;
#[path = "level03/a035_l03.rs"]
mod a035_l03;
#[path = "level04/a035_l04.rs"]
mod a035_l04;
#[path = "level05/a035_l05.rs"]
mod a035_l05;
#[path = "level06/a035_l06.rs"]
mod a035_l06;
#[path = "level07/a035_l07.rs"]
mod a035_l07;
#[path = "level08/a035_l08.rs"]
mod a035_l08;
#[path = "level01/a036_l01.rs"]
mod a036_l01;
#[path = "level02/a036_l02.rs"]
mod a036_l02;
#[path = "level03/a036_l03.rs"]
mod a036_l03;
#[path = "level04/a036_l04.rs"]
mod a036_l04;
#[path = "level05/a036_l05.rs"]
mod a036_l05;
#[path = "level06/a036_l06.rs"]
mod a036_l06;
#[path = "level07/a036_l07.rs"]
mod a036_l07;
#[path = "level08/a036_l08.rs"]
mod a036_l08;
#[path = "level01/a037_l01.rs"]
mod a037_l01;
#[path = "level02/a037_l02.rs"]
mod a037_l02;
#[path = "level03/a037_l03.rs"]
mod a037_l03;
#[path = "level04/a037_l04.rs"]
mod a037_l04;
#[path = "level05/a037_l05.rs"]
mod a037_l05;
#[path = "level06/a037_l06.rs"]
mod a037_l06;
#[path = "level07/a037_l07.rs"]
mod a037_l07;
#[path = "level08/a037_l08.rs"]
mod a037_l08;
#[path = "level01/a038_l01.rs"]
mod a038_l01;
#[path = "level02/a038_l02.rs"]
mod a038_l02;
#[path = "level03/a038_l03.rs"]
mod a038_l03;
#[path = "level04/a038_l04.rs"]
mod a038_l04;
#[path = "level05/a038_l05.rs"]
mod a038_l05;
#[path = "level06/a038_l06.rs"]
mod a038_l06;
#[path = "level07/a038_l07.rs"]
mod a038_l07;
#[path = "level08/a038_l08.rs"]
mod a038_l08;
#[path = "level01/a039_l01.rs"]
mod a039_l01;
#[path = "level02/a039_l02.rs"]
mod a039_l02;
#[path = "level03/a039_l03.rs"]
mod a039_l03;
#[path = "level04/a039_l04.rs"]
mod a039_l04;
#[path = "level05/a039_l05.rs"]
mod a039_l05;
#[path = "level06/a039_l06.rs"]
mod a039_l06;
#[path = "level07/a039_l07.rs"]
mod a039_l07;
#[path = "level08/a039_l08.rs"]
mod a039_l08;
#[path = "level01/a040_l01.rs"]
mod a040_l01;
#[path = "level02/a040_l02.rs"]
mod a040_l02;
#[path = "level03/a040_l03.rs"]
mod a040_l03;
#[path = "level04/a040_l04.rs"]
mod a040_l04;
#[path = "level05/a040_l05.rs"]
mod a040_l05;
#[path = "level06/a040_l06.rs"]
mod a040_l06;
#[path = "level07/a040_l07.rs"]
mod a040_l07;
#[path = "level08/a040_l08.rs"]
mod a040_l08;
#[path = "extra/ct01.rs"]
mod ct01;
#[path = "extra/ct02.rs"]
mod ct02;
#[path = "extra/ct03.rs"]
mod ct03;
#[path = "extra/ct04.rs"]
mod ct04;
#[path = "extra/ct05.rs"]
mod ct05;
#[path = "extra/ct06.rs"]
mod ct06;
#[path = "extra/ct07.rs"]
mod ct07;
#[path = "extra/ct08.rs"]
mod ct08;
#[path = "extra/ct09.rs"]
mod ct09;
#[path = "extra/ct10.rs"]
mod ct10;
#[path = "extra/ct11.rs"]
mod ct11;
#[path = "extra/ct12.rs"]
mod ct12;
#[path = "extra/ct13.rs"]
mod ct13;
#[path = "extra/ct14.rs"]
mod ct14;
#[path = "extra/ct15.rs"]
mod ct15;
#[path = "extra/ct16.rs"]
mod ct16;
#[path = "extra/ct17.rs"]
mod ct17;
#[path = "extra/ct18.rs"]
mod ct18;
#[path = "negative/fp01.rs"]
mod fp01;
#[path = "negative/fp02.rs"]
mod fp02;
#[path = "negative/fp03.rs"]
mod fp03;
#[path = "negative/fp04.rs"]
mod fp04;
#[path = "negative/fp05.rs"]
mod fp05;
#[path = "negative/fp06.rs"]
mod fp06;
#[path = "negative/fp07.rs"]
mod fp07;
#[path = "negative/fp08.rs"]
mod fp08;
#[path = "negative/fp09.rs"]
mod fp09;
#[path = "negative/fp10.rs"]
mod fp10;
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
        ("A001-L03", a001_l03::run),
        ("A002-L03", a002_l03::run),
        ("A003-L03", a003_l03::run),
        ("A004-L03", a004_l03::run),
        ("A005-L03", a005_l03::run),
        ("A006-L03", a006_l03::run),
        ("A007-L03", a007_l03::run),
        ("A008-L03", a008_l03::run),
        ("A009-L03", a009_l03::run),
        ("A010-L03", a010_l03::run),
        ("A011-L03", a011_l03::run),
        ("A012-L03", a012_l03::run),
        ("A013-L03", a013_l03::run),
        ("A014-L03", a014_l03::run),
        ("A015-L03", a015_l03::run),
        ("A016-L03", a016_l03::run),
        ("A017-L03", a017_l03::run),
        ("A018-L03", a018_l03::run),
        ("A019-L03", a019_l03::run),
        ("A020-L03", a020_l03::run),
        ("A021-L03", a021_l03::run),
        ("A022-L03", a022_l03::run),
        ("A023-L03", a023_l03::run),
        ("A024-L03", a024_l03::run),
        ("A025-L03", a025_l03::run),
        ("A026-L03", a026_l03::run),
        ("A027-L03", a027_l03::run),
        ("A028-L03", a028_l03::run),
        ("A029-L03", a029_l03::run),
        ("A030-L03", a030_l03::run),
        ("A031-L03", a031_l03::run),
        ("A032-L03", a032_l03::run),
        ("A033-L03", a033_l03::run),
        ("A034-L03", a034_l03::run),
        ("A035-L03", a035_l03::run),
        ("A036-L03", a036_l03::run),
        ("A037-L03", a037_l03::run),
        ("A038-L03", a038_l03::run),
        ("A039-L03", a039_l03::run),
        ("A040-L03", a040_l03::run),
        ("A001-L04", a001_l04::run),
        ("A002-L04", a002_l04::run),
        ("A003-L04", a003_l04::run),
        ("A004-L04", a004_l04::run),
        ("A005-L04", a005_l04::run),
        ("A006-L04", a006_l04::run),
        ("A007-L04", a007_l04::run),
        ("A008-L04", a008_l04::run),
        ("A009-L04", a009_l04::run),
        ("A010-L04", a010_l04::run),
        ("A011-L04", a011_l04::run),
        ("A012-L04", a012_l04::run),
        ("A013-L04", a013_l04::run),
        ("A014-L04", a014_l04::run),
        ("A015-L04", a015_l04::run),
        ("A016-L04", a016_l04::run),
        ("A017-L04", a017_l04::run),
        ("A018-L04", a018_l04::run),
        ("A019-L04", a019_l04::run),
        ("A020-L04", a020_l04::run),
        ("A021-L04", a021_l04::run),
        ("A022-L04", a022_l04::run),
        ("A023-L04", a023_l04::run),
        ("A024-L04", a024_l04::run),
        ("A025-L04", a025_l04::run),
        ("A026-L04", a026_l04::run),
        ("A027-L04", a027_l04::run),
        ("A028-L04", a028_l04::run),
        ("A029-L04", a029_l04::run),
        ("A030-L04", a030_l04::run),
        ("A031-L04", a031_l04::run),
        ("A032-L04", a032_l04::run),
        ("A033-L04", a033_l04::run),
        ("A034-L04", a034_l04::run),
        ("A035-L04", a035_l04::run),
        ("A036-L04", a036_l04::run),
        ("A037-L04", a037_l04::run),
        ("A038-L04", a038_l04::run),
        ("A039-L04", a039_l04::run),
        ("A040-L04", a040_l04::run),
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
        ("FP01", fp01::run),
        ("FP02", fp02::run),
        ("FP03", fp03::run),
        ("FP04", fp04::run),
        ("FP05", fp05::run),
        ("FP06", fp06::run),
        ("FP07", fp07::run),
        ("FP08", fp08::run),
        ("FP09", fp09::run),
        ("FP10", fp10::run),
        ("CT01", ct01::run),
        ("CT02", ct02::run),
        ("CT03", ct03::run),
        ("CT04", ct04::run),
        ("CT05", ct05::run),
        ("CT06", ct06::run),
        ("CT07", ct07::run),
        ("CT08", ct08::run),
        ("CT09", ct09::run),
        ("CT10", ct10::run),
        ("CT11", ct11::run),
        ("CT12", ct12::run),
        ("CT13", ct13::run),
        ("CT14", ct14::run),
        ("CT15", ct15::run),
        ("CT16", ct16::run),
        ("CT17", ct17::run),
        ("CT18", ct18::run),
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
