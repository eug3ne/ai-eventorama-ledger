use crate::foundation::{errors::CryptoError, types::Signature};

pub trait Sign: Send + Sync {
    fn sign(&self, message: &[u8]) -> Result<Signature, CryptoError>;
}

pub trait Verify: Send + Sync {
    fn verify(&self, message: &[u8], signature: &Signature) -> Result<(), CryptoError>;
}
