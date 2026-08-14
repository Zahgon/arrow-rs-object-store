
use crate::client::{
    CryptoProvider, HttpConnector, TokenCredentialProvider, crypto_provider, http_connector,
};
use crate::config::ConfigValue;
use crate::gcp::client::{GoogleCloudStorageClient, GoogleCloudStorageConfig};
use crate::gcp::credential::{
    ApplicationDefaultCredentials, DEFAULT_GCS_BASE_URL, InstanceCredentialProvider,
    ServiceAccountCredentials,
};
use crate::gcp::{
    GcpCredential, GcpCredentialProvider, GcpSigningCredential, GcpSigningCredentialProvider,
    GoogleCloudStorage, STORE, credential,
};
use crate::{ClientConfigKey, ClientOptions, Result, RetryConfig, StaticCredentialProvider};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

use super::credential::{AuthorizedUserSigningCredentials, InstanceSigningCredentialProvider};

const TOKEN_MIN_TTL: Duration = Duration::from_secs(4 * 60);

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Missing bucket name")]
    MissingBucketName {},

    #[error("One of service account path or service account key may be provided.")]
    ServiceAccountPathAndKeyProvided,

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

    #[error("GCP credential error: {}", source)]
    Credential { source: credential::Error },
}

impl From<Error> for crate::Error {
    fn from(err: Error) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone)]
pub struct GoogleCloudStorageBuilder {
    
    bucket_name: Option<String>,
    
    url: Option<String>,
    
    base_url: Option<String>,
    
    service_account_path: Option<String>,
    
    service_account_key: Option<String>,
    
    application_credentials_path: Option<String>,
    
    retry_config: RetryConfig,
    
    client_options: ClientOptions,
    
    credentials: Option<GcpCredentialProvider>,
    
    bearer_token: Option<String>,
    
    crypto: Option<Arc<dyn CryptoProvider>>,
    
    skip_signature: ConfigValue<bool>,
    
    signing_credentials: Option<GcpSigningCredentialProvider>,
    
    http_connector: Option<Arc<dyn HttpConnector>>,
}

#[derive(PartialEq, Eq, Hash, Clone, Debug, Copy, Serialize, Deserialize)]
#[non_exhaustive]
pub enum GoogleConfigKey {
    
    ServiceAccount,

    ServiceAccountKey,

    Bucket,

    BaseUrl,

    ApplicationCredentials,

    BearerToken,

    SkipSignature,

    Client(ClientConfigKey),
}

impl AsRef<str> for GoogleConfigKey {
    fn as_ref(&self) -> &str { panic!("STUB: not implemented") }
}

impl FromStr for GoogleConfigKey {
    type Err = crate::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> { panic!("STUB: not implemented") }
}

impl Default for GoogleCloudStorageBuilder {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl GoogleCloudStorageBuilder {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn from_env() -> Self { panic!("STUB: not implemented") }

    pub fn with_url(mut self, url: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_config(mut self, key: GoogleConfigKey, value: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn get_config_value(&self, key: &GoogleConfigKey) -> Option<String> { panic!("STUB: not implemented") }

    fn parse_url(&mut self, url: &str) -> Result<()> { panic!("STUB: not implemented") }

    pub fn with_bucket_name(mut self, bucket_name: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_base_url(mut self, base_url: &str) -> Self { panic!("STUB: not implemented") }

    pub fn with_service_account_path(mut self, service_account_path: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_service_account_key(mut self, service_account: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_application_credentials(
        mut self,
        application_credentials_path: impl Into<String>,
    ) -> Self { panic!("STUB: not implemented") }

    pub fn with_bearer_token(mut self, bearer_token: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_skip_signature(mut self, skip_signature: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_credentials(mut self, credentials: GcpCredentialProvider) -> Self { panic!("STUB: not implemented") }

    pub fn with_signing_credentials(mut self, credentials: GcpSigningCredentialProvider) -> Self { panic!("STUB: not implemented") }

    pub fn with_crypto_provider(mut self, provider: Arc<dyn CryptoProvider>) -> Self { panic!("STUB: not implemented") }

    pub fn with_retry(mut self, retry_config: RetryConfig) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_url(mut self, proxy_url: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_ca_certificate(mut self, proxy_ca_certificate: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_excludes(mut self, proxy_excludes: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_client_options(mut self, options: ClientOptions) -> Self { panic!("STUB: not implemented") }

    pub fn with_http_connector<C: HttpConnector>(mut self, connector: C) -> Self { panic!("STUB: not implemented") }

    pub fn build(mut self) -> Result<GoogleCloudStorage> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::io::Write;
    use tempfile::NamedTempFile;

    const FAKE_KEY: &str = r#"{"private_key": "private_key", "private_key_id": "private_key_id", "client_email":"client_email", "disable_oauth":true}"#;
    const FAKE_KEY_WITH_BASE_URL: &str = r#"{"private_key": "private_key", "private_key_id": "private_key_id", "client_email":"client_email", "disable_oauth":true, "gcs_base_url": "https://base-url-from-credentials:4443"}"#;

    #[test]
    fn gcs_test_service_account_key_and_path() {
        let mut tfile = NamedTempFile::new().unwrap();
        write!(tfile, "{FAKE_KEY}").unwrap();
        let _ = GoogleCloudStorageBuilder::new()
            .with_service_account_key(FAKE_KEY)
            .with_service_account_path(tfile.path().to_str().unwrap())
            .with_bucket_name("foo")
            .build()
            .unwrap_err();
    }

    #[test]
    fn gcs_test_config_from_map() {
        let google_service_account = "object_store:fake_service_account".to_string();
        let google_bucket_name = "object_store:fake_bucket".to_string();
        let options = HashMap::from([
            ("google_service_account", google_service_account.clone()),
            ("google_bucket_name", google_bucket_name.clone()),
        ]);

        let builder = options
            .iter()
            .fold(GoogleCloudStorageBuilder::new(), |builder, (key, value)| {
                builder.with_config(key.parse().unwrap(), value)
            });

        assert_eq!(
            builder.service_account_path.unwrap(),
            google_service_account.as_str()
        );
        assert_eq!(builder.bucket_name.unwrap(), google_bucket_name.as_str());
    }

    #[tokio::test]
    async fn gcs_test_config_aliases() {
        
        for alias in [
            "google_service_account",
            "service_account",
            "google_service_account_path",
            "service_account_path",
        ] {
            let builder = GoogleCloudStorageBuilder::new()
                .with_config(alias.parse().unwrap(), "/fake/path.json");
            assert_eq!("/fake/path.json", builder.service_account_path.unwrap());
        }

        for alias in ["google_service_account_key", "service_account_key"] {
            let builder =
                GoogleCloudStorageBuilder::new().with_config(alias.parse().unwrap(), FAKE_KEY);
            assert_eq!(FAKE_KEY, builder.service_account_key.unwrap());
        }

        for alias in [
            "google_bucket",
            "google_bucket_name",
            "bucket",
            "bucket_name",
        ] {
            let builder =
                GoogleCloudStorageBuilder::new().with_config(alias.parse().unwrap(), "fake_bucket");
            assert_eq!("fake_bucket", builder.bucket_name.unwrap());
        }

        for alias in ["google_bearer_token", "bearer_token"] {
            let gcs = GoogleCloudStorageBuilder::new()
                .with_config(alias.parse().unwrap(), "test-token")
                .with_bucket_name("fake_bucket")
                .build()
                .unwrap();

            let credential = gcs.credentials().get_credential().await.unwrap();
            assert_eq!(credential.bearer, "test-token");
        }
    }

    #[cfg(feature = "reqwest")]
    #[tokio::test]
    async fn gcs_test_proxy_url() {
        let mut tfile = NamedTempFile::new().unwrap();
        write!(tfile, "{FAKE_KEY}").unwrap();
        let service_account_path = tfile.path();
        let gcs = GoogleCloudStorageBuilder::new()
            .with_service_account_path(service_account_path.to_str().unwrap())
            .with_bucket_name("foo")
            .with_proxy_url("https://example.com")
            .build();
        assert!(gcs.is_ok());

        let err = GoogleCloudStorageBuilder::new()
            .with_service_account_path(service_account_path.to_str().unwrap())
            .with_bucket_name("foo")
            
            .with_proxy_url("dxx:ddd\\example.com")
            .build()
            .unwrap_err()
            .to_string();

        assert_eq!("Generic HTTP client error: builder error", err);
    }

    #[test]
    fn gcs_test_urls() {
        let mut builder = GoogleCloudStorageBuilder::new();
        builder.parse_url("gs://bucket/path").unwrap();
        assert_eq!(builder.bucket_name.as_deref(), Some("bucket"));

        builder.parse_url("gs://bucket.mydomain/path").unwrap();
        assert_eq!(builder.bucket_name.as_deref(), Some("bucket.mydomain"));

        builder.parse_url("mailto://bucket/path").unwrap_err();
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn gcs_test_service_account_key_only() {
        let _ = GoogleCloudStorageBuilder::new()
            .with_service_account_key(FAKE_KEY)
            .with_bucket_name("foo")
            .build()
            .unwrap();
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn gcs_test_with_base_url() {
        let no_base_url = GoogleCloudStorageBuilder::new()
            .with_bucket_name("foo")
            .build()
            .unwrap();
        assert_eq!(no_base_url.client.config().base_url, DEFAULT_GCS_BASE_URL);

        let explicit_override = GoogleCloudStorageBuilder::new()
            .with_bucket_name("foo")
            .with_base_url("https://explicitly-overridden:4443")
            .build()
            .unwrap();
        assert_eq!(
            explicit_override.client.config().base_url,
            "https://explicitly-overridden:4443"
        );

        let url_in_credentials = GoogleCloudStorageBuilder::new()
            .with_bucket_name("foo")
            .with_service_account_key(FAKE_KEY_WITH_BASE_URL)
            .build()
            .unwrap();
        assert_eq!(
            url_in_credentials.client.config().base_url,
            "https://base-url-from-credentials:4443"
        );

        let explicit_override_and_credentials = GoogleCloudStorageBuilder::new()
            .with_bucket_name("foo")
            .with_base_url("https://explicitly-overridden:4443") 
            .with_service_account_key(FAKE_KEY_WITH_BASE_URL)
            .build()
            .unwrap();
        assert_eq!(
            explicit_override_and_credentials.client.config().base_url,
            "https://explicitly-overridden:4443"
        );
    }

    #[test]
    fn gcs_test_config_get_value() {
        let google_service_account = "object_store:fake_service_account".to_string();
        let google_bucket_name = "object_store:fake_bucket".to_string();
        let google_bearer_token = "test-token".to_string();
        let builder = GoogleCloudStorageBuilder::new()
            .with_config(GoogleConfigKey::ServiceAccount, &google_service_account)
            .with_config(GoogleConfigKey::Bucket, &google_bucket_name)
            .with_config(GoogleConfigKey::BearerToken, &google_bearer_token);

        assert_eq!(
            builder
                .get_config_value(&GoogleConfigKey::ServiceAccount)
                .unwrap(),
            google_service_account
        );
        assert_eq!(
            builder.get_config_value(&GoogleConfigKey::Bucket).unwrap(),
            google_bucket_name
        );
        assert_eq!(
            builder
                .get_config_value(&GoogleConfigKey::BearerToken)
                .unwrap(),
            google_bearer_token
        );
    }

    #[test]
    fn gcs_test_with_credentials_clears_bearer_config_value() {
        let custom_creds = Arc::new(StaticCredentialProvider::new(GcpCredential {
            bearer: "custom-token".to_string(),
        }));

        let builder = GoogleCloudStorageBuilder::new()
            .with_bearer_token("test-token")
            .with_credentials(custom_creds);

        assert_eq!(
            builder.get_config_value(&GoogleConfigKey::BearerToken),
            None
        );
    }

    #[test]
    fn gcp_test_client_opts() {
        let key = "GOOGLE_PROXY_URL";
        if let Ok(config_key) = key.to_ascii_lowercase().parse() {
            assert_eq!(
                GoogleConfigKey::Client(ClientConfigKey::ProxyUrl),
                config_key
            );
        } else {
            panic!("{key} not propagated as ClientConfigKey");
        }
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn gcs_test_explicit_creds_skip_invalid_adc() {
        
        let mut valid_key_file = NamedTempFile::new().unwrap();
        write!(valid_key_file, "{FAKE_KEY}").unwrap();

        let mut invalid_adc_file = NamedTempFile::new().unwrap();
        invalid_adc_file
            .write_all(br#"{"type": "external_account_authorized_user", "audience": "test"}"#)
            .unwrap();

        let result = GoogleCloudStorageBuilder::new()
            .with_service_account_path(valid_key_file.path().to_str().unwrap())
            .with_application_credentials(invalid_adc_file.path().to_str().unwrap())
            .with_bucket_name("test-bucket")
            .build();

        assert!(
            result.is_ok(),
            "Build should succeed with explicit credentials despite invalid ADC: {:?}",
            result.err()
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn gcs_test_explicit_creds_with_service_account_key_skip_invalid_adc() {
        
        let mut invalid_adc_file = NamedTempFile::new().unwrap();
        invalid_adc_file
            .write_all(br#"{"type": "external_account_authorized_user", "audience": "test"}"#)
            .unwrap();

        let result = GoogleCloudStorageBuilder::new()
            .with_service_account_key(FAKE_KEY)
            .with_application_credentials(invalid_adc_file.path().to_str().unwrap())
            .with_bucket_name("test-bucket")
            .build();

        assert!(
            result.is_ok(),
            "Build should succeed with service account key despite invalid ADC: {:?}",
            result.err()
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn gcs_test_adc_error_propagated_without_explicit_creds() {
        
        let mut invalid_adc_file = NamedTempFile::new().unwrap();
        invalid_adc_file
            .write_all(br#"{"type": "external_account_authorized_user", "audience": "test"}"#)
            .unwrap();

        let result = GoogleCloudStorageBuilder::new()
            .with_application_credentials(invalid_adc_file.path().to_str().unwrap())
            .with_bucket_name("test-bucket")
            .build();

        assert!(
            result.is_err(),
            "Build should fail without explicit credentials and invalid ADC"
        );
        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("external_account_authorized_user"),
            "Error should mention unsupported credential type: {}",
            err_msg
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn gcs_test_with_credentials_skip_invalid_adc() {
        use crate::StaticCredentialProvider;

        let mut invalid_adc_file = NamedTempFile::new().unwrap();
        invalid_adc_file
            .write_all(br#"{"type": "external_account_authorized_user", "audience": "test"}"#)
            .unwrap();

        let custom_creds = Arc::new(StaticCredentialProvider::new(GcpCredential {
            bearer: "custom-token".to_string(),
        }));

        let result = GoogleCloudStorageBuilder::new()
            .with_credentials(custom_creds)
            .with_application_credentials(invalid_adc_file.path().to_str().unwrap())
            .with_bucket_name("test-bucket")
            .build();

        assert!(
            result.is_ok(),
            "Build should succeed with custom credentials despite invalid ADC: {:?}",
            result.err()
        );
    }
}
