use crate::*;
#[path = "a011_l06_source.rs"]
mod source;
pub fn run() {
    use hmac::Mac;
    let mut mac = source::select()(&random::<32>()).unwrap();
    let mut signer = mac.clone();
    signer.update(MESSAGE);
    let tag = signer.finalize().into_bytes();
    let mut verifier = mac.clone();
    verifier.update(MESSAGE);
    verifier.verify_slice(&tag).unwrap();
    mac.update(CHANGED);
    assert!(mac.verify_slice(&tag).is_err());
}
