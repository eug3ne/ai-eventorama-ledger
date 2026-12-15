#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("the cryptographic key or signature is invalid")]
    InvalidInput,
    #[error("signature verification failed")]
    VerificationFailed,
}
