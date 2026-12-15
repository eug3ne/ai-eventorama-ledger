use ed25519_dalek::{Signature as DalekSignature, Signer as _, SigningKey, Verifier as _};

use crate::foundation::{
    crypto::{Sign, Verify},
    errors::CryptoError,
    types::Signature,
};

pub struct Ed25519KeyPair {
    signing_key: SigningKey,
}

impl Ed25519KeyPair {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self {
            signing_key: SigningKey::from_bytes(&bytes),
        }
    }
}

impl Sign for Ed25519KeyPair {
    fn sign(&self, message: &[u8]) -> Result<Signature, CryptoError> {
        Ok(Signature(self.signing_key.sign(message).to_bytes()))
    }
}

impl Verify for Ed25519KeyPair {
    fn verify(&self, message: &[u8], signature: &Signature) -> Result<(), CryptoError> {
        let signature = DalekSignature::from_bytes(signature.as_bytes());
        self.signing_key
            .verifying_key()
            .verify(message, &signature)
            .map_err(|_| CryptoError::VerificationFailed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_verify_and_tampering_is_rejected() {
        let key_pair = Ed25519KeyPair::from_bytes([7; 32]);
        let signature = key_pair.sign(b"agentledger").expect("signing works");

        key_pair.verify(b"agentledger", &signature).expect("signature verifies");
        assert!(key_pair.verify(b"tampered", &signature).is_err());
    }
}
