use crate::*;
pub fn run() {
    let registry: [(
        u16,
        fn(&[u8]) -> Result<hmac::Hmac<sha2::Sha256>, hmac::digest::InvalidLength>,
    ); 1] = [(1, <hmac::Hmac<sha2::Sha256> as hmac::Mac>::new_from_slice)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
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
