use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

use rand::rngs::OsRng;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KeyPair {
    pub private_key: [u8; 32],
    pub public_key: [u8; 32],
}

pub fn generate_key_pair() -> KeyPair {
    let signing_key = SigningKey::generate(&mut OsRng);

    let verify_key = signing_key.verifying_key();

    let private_key = signing_key.to_bytes();

    let public_key = verify_key.to_bytes();


    KeyPair {
        private_key,
        public_key,
    }
}

pub fn sign(private_key: [u8; 32], msg: &[u8]) -> Signature {
    let sk = SigningKey::from_bytes(&private_key);

    sk.sign(msg)
}

pub fn verify(public_key: [u8; 32], msg: &[u8], sig: &Signature) -> bool {
    let pk = VerifyingKey::from_bytes(&public_key).unwrap();

    pk.verify(msg, sig).is_ok()
}
