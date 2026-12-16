use crate::*;
pub fn run() {
    let selected: fn(&[u8]) -> Result<hmac::Hmac<sha2::Sha256>, hmac::digest::InvalidLength> =
        <hmac::Hmac<sha2::Sha256> as hmac::Mac>::new_from_slice;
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
