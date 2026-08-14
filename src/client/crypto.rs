
use crate::Result;

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq)]
#[non_exhaustive]
pub enum DigestAlgorithm {
    
    Sha256,
}

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq)]
#[non_exhaustive]
pub enum SigningAlgorithm {
    
    RS256,
}

pub trait CryptoProvider: std::fmt::Debug + Send + Sync {
    
    fn digest(&self, algorithm: DigestAlgorithm) -> Result<Box<dyn DigestContext>>;

    fn hmac(&self, algorithm: DigestAlgorithm, secret: &[u8]) -> Result<Box<dyn HmacContext>>;

    fn sign(&self, algorithm: SigningAlgorithm, pem: &[u8]) -> Result<Box<dyn Signer>>;
}

pub trait DigestContext: Send {
    
    fn update(&mut self, data: &[u8]);

    fn finish(&mut self) -> Result<&[u8]>;
}

pub trait HmacContext: Send {
    
    fn update(&mut self, data: &[u8]);

    fn finish(&mut self) -> Result<&[u8]>;
}

pub trait Signer: Send + Sync {
    
    fn sign(&self, string_to_sign: &[u8]) -> Result<Vec<u8>>;
}

pub(crate) fn crypto_provider(custom: Option<&dyn CryptoProvider>) -> Result<&dyn CryptoProvider> { panic!("STUB: not implemented") }

#[cfg(all(feature = "ring", not(feature = "aws-lc-rs")))]
pub(crate) mod ring {
    use super::*;
    use ::ring::{digest, hmac, rand, signature};
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub(crate) enum RingError {
        #[error("No RSA key found in pem file")]
        MissingKey,

        #[error("Invalid RSA key: {}", source)]
        InvalidKey {
            #[from]
            source: ::ring::error::KeyRejected,
        },

        #[error("Error reading pem file: {}", source)]
        ReadPem {
            source: rustls_pki_types::pem::Error,
        },

        #[error("Error signing: {}", source)]
        Sign { source: ::ring::error::Unspecified },
    }

    impl From<RingError> for crate::Error {
        fn from(value: RingError) -> Self { panic!("STUB: not implemented") }
    }

    pub(crate) const PROVIDER: RingCryptoProvider = RingCryptoProvider { _private: () };

    #[derive(Debug, Default)]
    pub(crate) struct RingCryptoProvider {
        _private: (),
    }

    impl CryptoProvider for RingCryptoProvider {
        fn digest(&self, algorithm: DigestAlgorithm) -> Result<Box<dyn DigestContext>> { panic!("STUB: not implemented") }

        fn hmac(&self, algorithm: DigestAlgorithm, secret: &[u8]) -> Result<Box<dyn HmacContext>> { panic!("STUB: not implemented") }

        fn sign(&self, algorithm: SigningAlgorithm, pem: &[u8]) -> Result<Box<dyn Signer>> { panic!("STUB: not implemented") }
    }

    struct RingDigestContext {
        ctx: Option<digest::Context>,
        out: Option<digest::Digest>,
    }

    impl DigestContext for RingDigestContext {
        fn update(&mut self, data: &[u8]) { panic!("STUB: not implemented") }

        fn finish(&mut self) -> Result<&[u8]> { panic!("STUB: not implemented") }
    }

    struct RingHmacContext {
        ctx: Option<hmac::Context>,
        out: Option<hmac::Tag>,
    }

    impl HmacContext for RingHmacContext {
        fn update(&mut self, data: &[u8]) { panic!("STUB: not implemented") }

        fn finish(&mut self) -> Result<&[u8]> { panic!("STUB: not implemented") }
    }

    #[derive(Debug)]
    pub(crate) struct RsaKeyPair(signature::RsaKeyPair);

    impl RsaKeyPair {
        
        pub(crate) fn from_pem(encoded: &[u8]) -> Result<Self, RingError> { panic!("STUB: not implemented") }

        pub(crate) fn from_pkcs8(key: &[u8]) -> Result<Self, RingError> { panic!("STUB: not implemented") }

        pub(crate) fn from_der(key: &[u8]) -> Result<Self, RingError> { panic!("STUB: not implemented") }
    }

    impl Signer for RsaKeyPair {
        fn sign(&self, string_to_sign: &[u8]) -> Result<Vec<u8>> { panic!("STUB: not implemented") }
    }
}

#[cfg(feature = "aws-lc-rs")]
pub(crate) mod aws_lc_rs {
    use super::*;
    use ::aws_lc_rs::{digest, hmac, rand, signature};
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub(crate) enum AwsLcError {
        #[error("No RSA key found in pem file")]
        MissingKey,

        #[error("Invalid RSA key: {}", source)]
        InvalidKey {
            #[from]
            source: ::aws_lc_rs::error::KeyRejected,
        },

        #[error("Error reading pem file: {}", source)]
        ReadPem {
            source: rustls_pki_types::pem::Error,
        },

        #[error("Error signing: {}", source)]
        Sign {
            source: ::aws_lc_rs::error::Unspecified,
        },
    }

    impl From<AwsLcError> for crate::Error {
        fn from(value: AwsLcError) -> Self { panic!("STUB: not implemented") }
    }

    pub(crate) const PROVIDER: AwsLcCryptoProvider = AwsLcCryptoProvider { _private: () };

    #[derive(Debug, Default)]
    pub(crate) struct AwsLcCryptoProvider {
        _private: (),
    }

    impl CryptoProvider for AwsLcCryptoProvider {
        fn digest(&self, algorithm: DigestAlgorithm) -> Result<Box<dyn DigestContext>> { panic!("STUB: not implemented") }

        fn hmac(&self, algorithm: DigestAlgorithm, secret: &[u8]) -> Result<Box<dyn HmacContext>> { panic!("STUB: not implemented") }

        fn sign(&self, algorithm: SigningAlgorithm, pem: &[u8]) -> Result<Box<dyn Signer>> { panic!("STUB: not implemented") }
    }

    struct AwsLcDigestContext {
        ctx: Option<digest::Context>,
        out: Option<digest::Digest>,
    }

    impl DigestContext for AwsLcDigestContext {
        fn update(&mut self, data: &[u8]) { panic!("STUB: not implemented") }

        fn finish(&mut self) -> Result<&[u8]> { panic!("STUB: not implemented") }
    }

    struct AwsLcHmacContext {
        ctx: Option<hmac::Context>,
        out: Option<hmac::Tag>,
    }

    impl HmacContext for AwsLcHmacContext {
        fn update(&mut self, data: &[u8]) { panic!("STUB: not implemented") }

        fn finish(&mut self) -> Result<&[u8]> { panic!("STUB: not implemented") }
    }

    #[derive(Debug)]
    pub(crate) struct RsaKeyPair(signature::RsaKeyPair);

    impl RsaKeyPair {
        
        pub(crate) fn from_pem(encoded: &[u8]) -> Result<Self, AwsLcError> { panic!("STUB: not implemented") }

        pub(crate) fn from_pkcs8(key: &[u8]) -> Result<Self, AwsLcError> { panic!("STUB: not implemented") }

        pub(crate) fn from_der(key: &[u8]) -> Result<Self, AwsLcError> { panic!("STUB: not implemented") }
    }

    impl Signer for RsaKeyPair {
        fn sign(&self, string_to_sign: &[u8]) -> Result<Vec<u8>> { panic!("STUB: not implemented") }
    }
}
