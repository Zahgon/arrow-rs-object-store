
use crate::aws::client::{S3Client, S3Config};
use crate::aws::credential::{
    EKSPodCredentialProvider, InstanceCredentialProvider, SessionProvider, TaskCredentialProvider,
    WebIdentityProvider,
};
use crate::aws::{
    AmazonS3, AwsCredential, AwsCredentialProvider, Checksum, S3ConditionalPut, S3CopyIfNotExists,
    STORE,
};
use crate::client::{CryptoProvider, HttpConnector, TokenCredentialProvider, http_connector};
use crate::config::ConfigValue;
use crate::{ClientConfigKey, ClientOptions, Result, RetryConfig, StaticCredentialProvider};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use http::header::{HeaderMap, HeaderValue};
use itertools::Itertools;
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use tracing::debug;
use url::Url;

static DEFAULT_METADATA_ENDPOINT: &str = "http://169.254.169.254";

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Missing bucket name")]
    MissingBucketName,

    #[error("Missing AccessKeyId")]
    MissingAccessKeyId,

    #[error("Missing SecretAccessKey")]
    MissingSecretAccessKey,

    #[error("Unable parse source url. Url: {}, Error: {}", url, source)]
    UnableToParseUrl {
        source: url::ParseError,
        url: String,
    },

    #[error(
        "Unknown url scheme cannot be parsed into storage location: {}",
        scheme
    )]
    UnknownUrlScheme { scheme: String },

    #[error("URL did not match any known pattern for scheme: {}", url)]
    UrlNotRecognised { url: String },

    #[error("Configuration key: '{}' is not known.", key)]
    UnknownConfigurationKey { key: String },

    #[error("Invalid Zone suffix for bucket '{bucket}'")]
    ZoneSuffix { bucket: String },

    #[error(
        "Invalid encryption type: {}. Valid values are \"AES256\", \"sse:kms\", \"sse:kms:dsse\" and \"sse-c\".",
        passed
    )]
    InvalidEncryptionType { passed: String },

    #[error(
        "Invalid encryption header values. Header: {}, source: {}",
        header,
        source
    )]
    InvalidEncryptionHeader {
        header: &'static str,
        source: Box<dyn std::error::Error + Send + Sync + 'static>,
    },
}

impl From<Error> for crate::Error {
    fn from(source: Error) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Default, Clone)]
pub struct AmazonS3Builder {
    
    access_key_id: Option<String>,
    
    secret_access_key: Option<String>,
    
    region: Option<String>,
    
    bucket_name: Option<String>,
    
    endpoint: Option<String>,
    
    s3_endpoint: Option<String>,
    
    token: Option<String>,
    
    url: Option<String>,
    
    retry_config: RetryConfig,
    
    imdsv1_fallback: ConfigValue<bool>,
    
    virtual_hosted_style_request: ConfigValue<bool>,
    
    s3_express: ConfigValue<bool>,
    
    unsigned_payload: ConfigValue<bool>,
    
    checksum_algorithm: Option<ConfigValue<Checksum>>,
    
    metadata_endpoint: Option<String>,
    
    container_credentials_relative_uri: Option<String>,
    
    container_credentials_full_uri: Option<String>,
    
    container_authorization_token_file: Option<String>,
    
    web_identity_token_file: Option<String>,
    
    role_arn: Option<String>,
    
    role_session_name: Option<String>,
    
    sts_endpoint: Option<String>,
    
    client_options: ClientOptions,
    
    credentials: Option<AwsCredentialProvider>,
    
    crypto: Option<Arc<dyn CryptoProvider>>,
    
    skip_signature: ConfigValue<bool>,
    
    copy_if_not_exists: Option<ConfigValue<S3CopyIfNotExists>>,
    
    conditional_put: ConfigValue<S3ConditionalPut>,
    
    disable_tagging: ConfigValue<bool>,
    
    disable_bulk_delete: ConfigValue<bool>,
    
    encryption_type: Option<ConfigValue<S3EncryptionType>>,
    encryption_kms_key_id: Option<String>,
    encryption_bucket_key_enabled: Option<ConfigValue<bool>>,
    
    encryption_customer_key_base64: Option<String>,
    
    request_payer: ConfigValue<RequesterPayer>,
    
    http_connector: Option<Arc<dyn HttpConnector>>,
}

#[derive(PartialEq, Eq, Hash, Clone, Debug, Copy, Serialize, Deserialize)]
#[non_exhaustive]
pub enum AmazonS3ConfigKey {
    
    AccessKeyId,

    SecretAccessKey,

    Region,

    DefaultRegion,

    Bucket,

    Endpoint,

    S3Endpoint,

    Token,

    ImdsV1Fallback,

    VirtualHostedStyleRequest,

    UnsignedPayload,

    Checksum,

    MetadataEndpoint,

    ContainerCredentialsRelativeUri,

    ContainerCredentialsFullUri,

    ContainerAuthorizationTokenFile,

    WebIdentityTokenFile,

    RoleArn,

    RoleSessionName,

    StsEndpoint,

    CopyIfNotExists,

    ConditionalPut,

    SkipSignature,

    DisableTagging,

    DisableBulkDelete,

    S3Express,

    RequestPayer,

    Client(ClientConfigKey),

    Encryption(S3EncryptionConfigKey),
}

impl AsRef<str> for AmazonS3ConfigKey {
    fn as_ref(&self) -> &str { panic!("STUB: not implemented") }
}

impl FromStr for AmazonS3ConfigKey {
    type Err = crate::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> { panic!("STUB: not implemented") }
}

impl AmazonS3Builder {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn from_env() -> Self { panic!("STUB: not implemented") }

    pub fn with_url(mut self, url: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_config(mut self, key: AmazonS3ConfigKey, value: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn get_config_value(&self, key: &AmazonS3ConfigKey) -> Option<String> { panic!("STUB: not implemented") }

    fn parse_url(&mut self, url: &str) -> Result<()> { panic!("STUB: not implemented") }

    pub fn with_access_key_id(mut self, access_key_id: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_secret_access_key(mut self, secret_access_key: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_token(mut self, token: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_region(mut self, region: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_bucket_name(mut self, bucket_name: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_credentials(mut self, credentials: AwsCredentialProvider) -> Self { panic!("STUB: not implemented") }

    pub fn with_crypto_provider(mut self, provider: Arc<dyn CryptoProvider>) -> Self { panic!("STUB: not implemented") }

    pub fn with_allow_http(mut self, allow_http: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_virtual_hosted_style_request(mut self, virtual_hosted_style_request: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_s3_express(mut self, s3_express: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_retry(mut self, retry_config: RetryConfig) -> Self { panic!("STUB: not implemented") }

    pub fn with_imdsv1_fallback(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_unsigned_payload(mut self, unsigned_payload: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_skip_signature(mut self, skip_signature: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_checksum_algorithm(mut self, checksum_algorithm: Checksum) -> Self { panic!("STUB: not implemented") }

    pub fn with_metadata_endpoint(mut self, endpoint: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_url(mut self, proxy_url: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_ca_certificate(mut self, proxy_ca_certificate: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_excludes(mut self, proxy_excludes: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_client_options(mut self, options: ClientOptions) -> Self { panic!("STUB: not implemented") }

    pub fn with_copy_if_not_exists(mut self, config: S3CopyIfNotExists) -> Self { panic!("STUB: not implemented") }

    pub fn with_conditional_put(mut self, config: S3ConditionalPut) -> Self { panic!("STUB: not implemented") }

    pub fn with_disable_tagging(mut self, ignore: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_disable_bulk_delete(mut self, disable: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_sse_kms_encryption(mut self, kms_key_id: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_dsse_kms_encryption(mut self, kms_key_id: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_ssec_encryption(mut self, customer_key_base64: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_bucket_key(mut self, enabled: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_request_payer(mut self, enabled: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_http_connector<C: HttpConnector>(mut self, connector: C) -> Self { panic!("STUB: not implemented") }

    pub fn build(mut self) -> Result<AmazonS3> { panic!("STUB: not implemented") }
}

fn parse_bucket_az(bucket: &str) -> Option<&str> { panic!("STUB: not implemented") }

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct RequesterPayer(bool);

impl crate::config::Parse for RequesterPayer {
    fn parse(v: &str) -> Result<Self> { panic!("STUB: not implemented") }
}

impl From<bool> for RequesterPayer {
    fn from(value: bool) -> Self { panic!("STUB: not implemented") }
}

impl From<RequesterPayer> for bool {
    fn from(value: RequesterPayer) -> Self { panic!("STUB: not implemented") }
}

impl std::fmt::Display for RequesterPayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

#[derive(PartialEq, Eq, Hash, Clone, Debug, Copy, Serialize, Deserialize)]
#[non_exhaustive]
pub enum S3EncryptionConfigKey {
    
    ServerSideEncryption,
    
    KmsKeyId,
    
    BucketKeyEnabled,

    CustomerEncryptionKey,
}

impl AsRef<str> for S3EncryptionConfigKey {
    fn as_ref(&self) -> &str { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone)]
enum S3EncryptionType {
    S3,
    SseKms,
    DsseKms,
    SseC,
}

impl crate::config::Parse for S3EncryptionType {
    fn parse(s: &str) -> Result<Self> { panic!("STUB: not implemented") }
}

impl From<&S3EncryptionType> for &'static str {
    fn from(value: &S3EncryptionType) -> Self { panic!("STUB: not implemented") }
}

impl std::fmt::Display for S3EncryptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Default, Clone, Debug)]
pub(super) struct S3EncryptionHeaders(pub HeaderMap);

impl S3EncryptionHeaders {
    fn try_new(
        encryption_type: &S3EncryptionType,
        encryption_kms_key_id: Option<String>,
        bucket_key_enabled: Option<bool>,
        encryption_customer_key_base64: Option<String>,
    ) -> Result<Self> { panic!("STUB: not implemented") }
}

impl From<S3EncryptionHeaders> for HeaderMap {
    fn from(headers: S3EncryptionHeaders) -> Self { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn s3_test_config_from_map() {
        let aws_access_key_id = "object_store:fake_access_key_id".to_string();
        let aws_secret_access_key = "object_store:fake_secret_key".to_string();
        let aws_default_region = "object_store:fake_default_region".to_string();
        let aws_endpoint = "object_store:fake_endpoint".to_string();
        let aws_session_token = "object_store:fake_session_token".to_string();
        let options = HashMap::from([
            ("aws_access_key_id", aws_access_key_id.clone()),
            ("aws_secret_access_key", aws_secret_access_key),
            ("aws_default_region", aws_default_region.clone()),
            ("aws_endpoint", aws_endpoint.clone()),
            ("aws_session_token", aws_session_token.clone()),
            ("aws_unsigned_payload", "true".to_string()),
            ("aws_checksum_algorithm", "sha256".to_string()),
        ]);

        let builder = options
            .into_iter()
            .fold(AmazonS3Builder::new(), |builder, (key, value)| {
                builder.with_config(key.parse().unwrap(), value)
            })
            .with_config(AmazonS3ConfigKey::SecretAccessKey, "new-secret-key");

        assert_eq!(builder.access_key_id.unwrap(), aws_access_key_id.as_str());
        assert_eq!(builder.secret_access_key.unwrap(), "new-secret-key");
        assert_eq!(builder.region.unwrap(), aws_default_region);
        assert_eq!(builder.endpoint.unwrap(), aws_endpoint);
        assert_eq!(builder.token.unwrap(), aws_session_token);
        assert_eq!(
            builder.checksum_algorithm.unwrap().get().unwrap(),
            Checksum::SHA256
        );
        assert!(builder.unsigned_payload.get().unwrap());
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn s3_test_endpoint_url_s3_config() {
        
        let key: AmazonS3ConfigKey = "aws_endpoint_url_s3".parse().unwrap();
        assert!(matches!(key, AmazonS3ConfigKey::S3Endpoint));

        let s3 = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::Endpoint, "http://generic-endpoint")
            .with_config(AmazonS3ConfigKey::S3Endpoint, "http://s3-specific-endpoint")
            .with_bucket_name("test-bucket")
            .build()
            .unwrap();
        assert_eq!(
            s3.client.config.bucket_endpoint,
            "http://s3-specific-endpoint/test-bucket"
        );

        let s3 = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::S3Endpoint, "http://s3-specific-endpoint")
            .with_config(AmazonS3ConfigKey::Endpoint, "http://generic-endpoint")
            .with_bucket_name("test-bucket")
            .build()
            .unwrap();
        assert_eq!(
            s3.client.config.bucket_endpoint,
            "http://s3-specific-endpoint/test-bucket"
        );
    }

    #[test]
    fn s3_test_config_get_value() {
        let aws_access_key_id = "object_store:fake_access_key_id".to_string();
        let aws_secret_access_key = "object_store:fake_secret_key".to_string();
        let aws_default_region = "object_store:fake_default_region".to_string();
        let aws_endpoint = "object_store:fake_endpoint".to_string();
        let aws_session_token = "object_store:fake_session_token".to_string();

        let builder = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::AccessKeyId, &aws_access_key_id)
            .with_config(AmazonS3ConfigKey::SecretAccessKey, &aws_secret_access_key)
            .with_config(AmazonS3ConfigKey::DefaultRegion, &aws_default_region)
            .with_config(AmazonS3ConfigKey::Endpoint, &aws_endpoint)
            .with_config(AmazonS3ConfigKey::Token, &aws_session_token)
            .with_config(AmazonS3ConfigKey::UnsignedPayload, "true")
            .with_config("aws_server_side_encryption".parse().unwrap(), "AES256")
            .with_config("aws_sse_kms_key_id".parse().unwrap(), "some_key_id")
            .with_config("aws_sse_bucket_key_enabled".parse().unwrap(), "true")
            .with_config(
                "aws_sse_customer_key_base64".parse().unwrap(),
                "some_customer_key",
            );

        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::AccessKeyId)
                .unwrap(),
            aws_access_key_id
        );
        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::SecretAccessKey)
                .unwrap(),
            aws_secret_access_key
        );
        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::DefaultRegion)
                .unwrap(),
            aws_default_region
        );
        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::Endpoint)
                .unwrap(),
            aws_endpoint
        );
        assert_eq!(
            builder.get_config_value(&AmazonS3ConfigKey::Token).unwrap(),
            aws_session_token
        );
        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::UnsignedPayload)
                .unwrap(),
            "true"
        );
        assert_eq!(
            builder
                .get_config_value(&"aws_server_side_encryption".parse().unwrap())
                .unwrap(),
            "AES256"
        );
        assert_eq!(
            builder
                .get_config_value(&"aws_sse_kms_key_id".parse().unwrap())
                .unwrap(),
            "some_key_id"
        );
        assert_eq!(
            builder
                .get_config_value(&"aws_sse_bucket_key_enabled".parse().unwrap())
                .unwrap(),
            "true"
        );
        assert_eq!(
            builder
                .get_config_value(&"aws_sse_customer_key_base64".parse().unwrap())
                .unwrap(),
            "some_customer_key"
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn s3_default_region() {
        let builder = AmazonS3Builder::new()
            .with_bucket_name("foo")
            .build()
            .unwrap();
        assert_eq!(builder.client.config.region, "us-east-1");
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn s3_test_bucket_endpoint() {
        let builder = AmazonS3Builder::new()
            .with_endpoint("http://some.host:1234")
            .with_bucket_name("foo")
            .build()
            .unwrap();
        assert_eq!(
            builder.client.config.bucket_endpoint,
            "http://some.host:1234/foo"
        );

        let builder = AmazonS3Builder::new()
            .with_endpoint("http://some.host:1234/")
            .with_bucket_name("foo")
            .build()
            .unwrap();
        assert_eq!(
            builder.client.config.bucket_endpoint,
            "http://some.host:1234/foo"
        );
    }

    #[test]
    fn s3_test_urls() {
        let mut builder = AmazonS3Builder::new();
        builder.parse_url("s3://bucket/path").unwrap();
        assert_eq!(builder.bucket_name, Some("bucket".to_string()));

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("s3://buckets.can.have.dots/path")
            .unwrap();
        assert_eq!(
            builder.bucket_name,
            Some("buckets.can.have.dots".to_string())
        );

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://s3.region.amazonaws.com")
            .unwrap();
        assert_eq!(builder.region, Some("region".to_string()));

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://s3.region.amazonaws.com/bucket")
            .unwrap();
        assert_eq!(builder.region, Some("region".to_string()));
        assert_eq!(builder.bucket_name, Some("bucket".to_string()));

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://s3.region.amazonaws.com/bucket.with.dot/path")
            .unwrap();
        assert_eq!(builder.region, Some("region".to_string()));
        assert_eq!(builder.bucket_name, Some("bucket.with.dot".to_string()));

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://bucket.s3.amazonaws.com")
            .unwrap();
        assert_eq!(builder.bucket_name, Some("bucket".to_string()));
        assert!(builder.virtual_hosted_style_request.get().unwrap());

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://bucket.s3.region.amazonaws.com")
            .unwrap();
        assert_eq!(builder.bucket_name, Some("bucket".to_string()));
        assert_eq!(builder.region, Some("region".to_string()));
        assert!(builder.virtual_hosted_style_request.get().unwrap());

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://s3.dualstack.us-east-1.amazonaws.com/bucket/path")
            .unwrap();
        assert_eq!(builder.region, Some("us-east-1".to_string()));
        assert_eq!(builder.bucket_name, Some("bucket".to_string()));
        assert_eq!(
            builder.endpoint,
            Some("https://s3.dualstack.us-east-1.amazonaws.com".to_string())
        );
        assert!(!builder.virtual_hosted_style_request.get().unwrap());

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://bucket.s3.dualstack.us-east-1.amazonaws.com")
            .unwrap();
        assert_eq!(builder.bucket_name, Some("bucket".to_string()));
        assert_eq!(builder.region, Some("us-east-1".to_string()));
        assert_eq!(
            builder.endpoint,
            Some("https://bucket.s3.dualstack.us-east-1.amazonaws.com".to_string())
        );
        assert!(builder.virtual_hosted_style_request.get().unwrap());

        let mut builder = AmazonS3Builder::new();
        builder
            .parse_url("https://account123.r2.cloudflarestorage.com/bucket-123")
            .unwrap();

        assert_eq!(builder.bucket_name, Some("bucket-123".to_string()));
        assert_eq!(builder.region, Some("auto".to_string()));
        assert_eq!(
            builder.endpoint,
            Some("https://account123.r2.cloudflarestorage.com".to_string())
        );

        let err_cases = [
            "mailto://bucket/path",
            "https://s3.bucket.mydomain.com",
            "https://s3.bucket.foo.amazonaws.com",
            "https://bucket.mydomain.region.amazonaws.com",
            "https://bucket.s3.region.bar.amazonaws.com",
            "https://bucket.foo.s3.amazonaws.com",
        ];
        let mut builder = AmazonS3Builder::new();
        for case in err_cases {
            builder.parse_url(case).unwrap_err();
        }
    }

    #[cfg(feature = "reqwest")]
    #[tokio::test]
    async fn s3_test_proxy_url() {
        let s3 = AmazonS3Builder::new()
            .with_access_key_id("access_key_id")
            .with_secret_access_key("secret_access_key")
            .with_region("region")
            .with_bucket_name("bucket_name")
            .with_allow_http(true)
            .with_proxy_url("https://example.com")
            .build();

        assert!(s3.is_ok());

        let err = AmazonS3Builder::new()
            .with_access_key_id("access_key_id")
            .with_secret_access_key("secret_access_key")
            .with_region("region")
            .with_bucket_name("bucket_name")
            .with_allow_http(true)
            
            .with_proxy_url("dxx:ddd\\example.com")
            .build()
            .unwrap_err()
            .to_string();

        assert_eq!("Generic HTTP client error: builder error", err);
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_invalid_config() {
        let err = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::ImdsV1Fallback, "enabled")
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap_err()
            .to_string();

        assert_eq!(
            err,
            "Generic Config error: failed to parse \"enabled\" as boolean"
        );

        let err = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::Checksum, "md5")
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap_err()
            .to_string();

        assert_eq!(
            err,
            "Generic Config error: \"md5\" is not a valid checksum algorithm"
        );

        let err = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::RequestPayer, "requestr")
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap_err()
            .to_string();

        assert_eq!(
            err,
            "Generic Config error: failed to parse \"requestr\" as boolean"
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_request_payer_config() {
        let s3 = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::RequestPayer, "requester")
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap();
        assert!(s3.client.config.request_payer);

        let s3 = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::RequestPayer, "REQUESTER")
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap();
        assert!(s3.client.config.request_payer);

        let s3 = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::RequestPayer, "true")
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap();
        assert!(s3.client.config.request_payer);

        let s3 = AmazonS3Builder::new()
            .with_config(AmazonS3ConfigKey::RequestPayer, "false")
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap();
        assert!(!s3.client.config.request_payer);

        let s3 = AmazonS3Builder::new()
            .with_request_payer(true)
            .with_bucket_name("bucket")
            .with_region("region")
            .build()
            .unwrap();
        assert!(s3.client.config.request_payer);
    }

    #[test]
    fn test_parse_bucket_az() {
        let cases = [
            ("bucket-base-name--usw2-az1--x-s3", Some("usw2-az1")),
            ("bucket-base--name--azid--x-s3", Some("azid")),
            ("bucket-base-name--use1-az4--xa-s3", Some("use1-az4")),
            ("bucket-base--name--azid--xa-s3", Some("azid")),
            ("bucket-base-name", None),
            ("bucket-base-name--x-s3", None),
            ("bucket-base-name--xa-s3", None),
        ];

        for (bucket, expected) in cases {
            assert_eq!(parse_bucket_az(bucket), expected)
        }
    }

    #[test]
    fn aws_test_client_opts() {
        let key = "AWS_PROXY_URL";
        if let Ok(config_key) = key.to_ascii_lowercase().parse() {
            assert_eq!(
                AmazonS3ConfigKey::Client(ClientConfigKey::ProxyUrl),
                config_key
            );
        } else {
            panic!("{key} not propagated as ClientConfigKey");
        }
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_builder_eks_with_config() {
        let builder = AmazonS3Builder::new()
            .with_bucket_name("some-bucket")
            .with_config(
                AmazonS3ConfigKey::ContainerCredentialsFullUri,
                "https://127.0.0.1/eks-credentials",
            )
            .with_config(
                AmazonS3ConfigKey::ContainerAuthorizationTokenFile,
                "/tmp/fake-bearer-token",
            );

        let s3 = builder.build().expect("should build successfully");
        let creds = &s3.client.config.credentials;
        let debug_str = format!("{creds:?}");
        assert!(
            debug_str.contains("EKSPodCredentialProvider"),
            "expected EKS provider but got: {debug_str}"
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_builder_web_identity_with_config() {
        let builder = AmazonS3Builder::new()
            .with_bucket_name("some-bucket")
            .with_config(
                AmazonS3ConfigKey::WebIdentityTokenFile,
                "/tmp/fake-token-file",
            )
            .with_config(
                AmazonS3ConfigKey::RoleArn,
                "arn:aws:iam::123456789012:role/test-role",
            )
            .with_config(AmazonS3ConfigKey::RoleSessionName, "TestSession")
            .with_config(
                AmazonS3ConfigKey::StsEndpoint,
                "https://sts.us-west-2.amazonaws.com",
            );

        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::WebIdentityTokenFile)
                .unwrap(),
            "/tmp/fake-token-file"
        );
        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::RoleArn)
                .unwrap(),
            "arn:aws:iam::123456789012:role/test-role"
        );
        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::RoleSessionName)
                .unwrap(),
            "TestSession"
        );
        assert_eq!(
            builder
                .get_config_value(&AmazonS3ConfigKey::StsEndpoint)
                .unwrap(),
            "https://sts.us-west-2.amazonaws.com"
        );

        let s3 = builder.build().expect("should build successfully");
        let creds = &s3.client.config.credentials;
        let debug_str = format!("{creds:?}");
        assert!(
            debug_str.contains("TokenCredentialProvider"),
            "expected TokenCredentialProvider but got: {debug_str}"
        );
    }
}
