use crate::*;
pub fn run() {
    let width = 32 * 8 + 0;
    let selected: fn(&[u8]) -> Result<hmac::Hmac<sha2::Sha256>, hmac::digest::InvalidLength> =
        match width {
            256 => <hmac::Hmac<sha2::Sha256> as hmac::Mac>::new_from_slice,
            _ => panic!("Unsupported width"),
        };
    use hmac::Mac;
    let mut mac = selected(&random::<32>()).unwrap();
    let mut signer = mac.clone();
    signer.update(MESSAGE);
    let tag = signer.finalize().into_bytes();
    let mut verifier = mac.clone();
    verifier.update(MESSAGE);
    verifier.verify_slice(&tag).unwrap();
    mac.update(CHANGED);
    assert!(mac.verify_slice(&tag).is_err());
}
