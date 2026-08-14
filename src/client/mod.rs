
pub(crate) mod backoff;

#[cfg(not(target_arch = "wasm32"))]
mod dns;
#[cfg(not(target_arch = "wasm32"))]
pub use dns::{DnsError, DnsFuture, DnsResolver};

#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
pub(crate) mod mock_server;

pub(crate) mod retry;

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
pub(crate) mod pagination;

pub(crate) mod get;

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
pub(crate) mod list;

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
pub(crate) mod token;

pub(crate) mod header;

#[cfg(any(feature = "aws-base", feature = "gcp-base"))]
pub(crate) mod s3;

pub(crate) mod builder;
mod http;

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
pub(crate) mod parts;
pub use http::*;

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
mod crypto;

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
pub use crypto::*;

use ::http::header::{HeaderMap, HeaderValue};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
use reqwest::{NoProxy, Proxy};

use crate::config::{ConfigValue, fmt_duration};
use crate::path::Path;
use crate::{GetOptions, Result};

#[cfg(feature = "reqwest")]
fn map_client_error(e: reqwest::Error) -> super::Error { panic!("STUB: not implemented") }

#[cfg(feature = "reqwest")]
static DEFAULT_USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);

#[derive(PartialEq, Eq, Hash, Clone, Debug, Copy, Deserialize, Serialize)]
#[non_exhaustive]
pub enum ClientConfigKey {
    
    AllowHttp,
    
    AllowInvalidCertificates,
    
    NoSystemCertificates,
    
    ConnectTimeout,
    
    DefaultContentType,
    
    Http1Only,
    
    Http2KeepAliveInterval,
    
    Http2KeepAliveTimeout,
    
    Http2KeepAliveWhileIdle,
    
    Http2MaxFrameSize,
    
    Http2Only,
    
    PoolIdleTimeout,
    
    PoolMaxIdlePerHost,
    
    ProxyUrl,
    
    ProxyCaCertificate,
    
    ProxyExcludes,
    
    RandomizeAddresses,
    
    ReadTimeout,
    
    Timeout,
    
    UserAgent,
}

impl AsRef<str> for ClientConfigKey {
    fn as_ref(&self) -> &str { panic!("STUB: not implemented") }
}

impl FromStr for ClientConfigKey {
    type Err = super::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone)]
#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
pub struct Certificate(reqwest::tls::Certificate);

#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
impl Certificate {
    
    pub fn from_pem(pem: &[u8]) -> Result<Self> { panic!("STUB: not implemented") }

    pub fn from_pem_bundle(pem_bundle: &[u8]) -> Result<Vec<Self>> { panic!("STUB: not implemented") }

    pub fn from_der(der: &[u8]) -> Result<Self> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone)]
pub struct ClientOptions {
    user_agent: Option<ConfigValue<HeaderValue>>,
    #[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
    root_certificates: Vec<Certificate>,
    no_system_certificates: ConfigValue<bool>,
    content_type_map: HashMap<String, String>,
    default_content_type: Option<String>,
    default_headers: Option<HeaderMap>,
    proxy_url: Option<String>,
    proxy_ca_certificate: Option<String>,
    proxy_excludes: Option<String>,
    allow_http: ConfigValue<bool>,
    allow_invalid_certificates: ConfigValue<bool>,
    timeout: Option<ConfigValue<Duration>>,
    connect_timeout: Option<ConfigValue<Duration>>,
    read_timeout: Option<ConfigValue<Duration>>,
    pool_idle_timeout: Option<ConfigValue<Duration>>,
    pool_max_idle_per_host: Option<ConfigValue<usize>>,
    http2_keep_alive_interval: Option<ConfigValue<Duration>>,
    http2_keep_alive_timeout: Option<ConfigValue<Duration>>,
    http2_keep_alive_while_idle: ConfigValue<bool>,
    http2_max_frame_size: Option<ConfigValue<u32>>,
    http1_only: ConfigValue<bool>,
    http2_only: ConfigValue<bool>,
    randomize_addresses: ConfigValue<bool>,
    #[cfg(not(target_arch = "wasm32"))]
    dns_resolver: Option<Arc<dyn DnsResolver>>,
}

impl Default for ClientOptions {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl ClientOptions {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn with_config(mut self, key: ClientConfigKey, value: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn get_config_value(&self, key: &ClientConfigKey) -> Option<String> { panic!("STUB: not implemented") }

    pub fn with_user_agent(mut self, agent: HeaderValue) -> Self { panic!("STUB: not implemented") }

    #[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
    pub fn with_root_certificate(mut self, certificate: Certificate) -> Self { panic!("STUB: not implemented") }

    pub fn with_default_content_type(mut self, mime: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_content_type_for_suffix(
        mut self,
        extension: impl Into<String>,
        mime: impl Into<String>,
    ) -> Self { panic!("STUB: not implemented") }

    pub fn with_default_headers(mut self, headers: HeaderMap) -> Self { panic!("STUB: not implemented") }

    pub fn with_allow_http(mut self, allow_http: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_allow_invalid_certificates(mut self, allow_invalid_certificates: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_no_system_certificates(mut self, no_certs: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_http1_only(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_http2_only(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_allow_http2(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_url(mut self, proxy_url: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_ca_certificate(mut self, proxy_ca_certificate: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_proxy_excludes(mut self, proxy_excludes: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_timeout(mut self, timeout: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_timeout_disabled(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_connect_timeout_disabled(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_read_timeout(mut self, timeout: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_read_timeout_disabled(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_pool_idle_timeout(mut self, timeout: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_pool_max_idle_per_host(mut self, max: usize) -> Self { panic!("STUB: not implemented") }

    pub fn with_http2_keep_alive_interval(mut self, interval: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_http2_keep_alive_timeout(mut self, interval: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_http2_keep_alive_while_idle(mut self) -> Self { panic!("STUB: not implemented") }

    pub fn with_http2_max_frame_size(mut self, sz: u32) -> Self { panic!("STUB: not implemented") }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_dns_resolver(mut self, resolver: Arc<dyn DnsResolver>) -> Self { panic!("STUB: not implemented") }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn dns_resolver(&self) -> Option<&Arc<dyn DnsResolver>> { panic!("STUB: not implemented") }

    pub fn get_default_headers(&self) -> Option<&HeaderMap> { panic!("STUB: not implemented") }

    pub fn get_content_type(&self, path: &Path) -> Option<&str> { panic!("STUB: not implemented") }

    #[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
    pub(crate) fn metadata_options(&self) -> Self { panic!("STUB: not implemented") }

    #[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
    pub(crate) fn client(&self) -> Result<reqwest::Client> { panic!("STUB: not implemented") }

    #[cfg(all(feature = "reqwest", target_arch = "wasm32", target_os = "unknown"))]
    pub(crate) fn client(&self) -> Result<reqwest::Client> { panic!("STUB: not implemented") }
}

pub(crate) trait GetOptionsExt {
    fn with_get_options(self, options: GetOptions) -> Self;
}

impl GetOptionsExt for HttpRequestBuilder {
    fn with_get_options(mut self, options: GetOptions) -> Self { panic!("STUB: not implemented") }
}

#[async_trait]
pub trait CredentialProvider: std::fmt::Debug + Send + Sync {
    
    type Credential;

    async fn get_credential(&self) -> Result<Arc<Self::Credential>>;
}

#[derive(Debug)]
pub struct StaticCredentialProvider<T> {
    credential: Arc<T>,
}

impl<T> StaticCredentialProvider<T> {
    
    pub fn new(credential: T) -> Self { panic!("STUB: not implemented") }
}

#[async_trait]
impl<T> CredentialProvider for StaticCredentialProvider<T>
where
    T: std::fmt::Debug + Send + Sync,
{
    type Credential = T;

    async fn get_credential(&self) -> Result<Arc<T>> { panic!("STUB: not implemented") }
}

#[cfg(any(feature = "aws-base", feature = "azure-base", feature = "gcp-base"))]
mod cloud {
    use super::*;
    use crate::RetryConfig;
    use crate::client::token::{TemporaryToken, TokenCache};

    #[derive(Debug)]
    pub(crate) struct TokenCredentialProvider<T: TokenProvider> {
        inner: T,
        client: HttpClient,
        retry: RetryConfig,
        cache: TokenCache<Arc<T::Credential>>,
    }

    impl<T: TokenProvider> TokenCredentialProvider<T> {
        pub(crate) fn new(inner: T, client: HttpClient, retry: RetryConfig) -> Self { panic!("STUB: not implemented") }

        #[cfg(any(feature = "aws-base", feature = "gcp-base"))]
        pub(crate) fn with_min_ttl(mut self, min_ttl: Duration) -> Self { panic!("STUB: not implemented") }
    }

    #[async_trait]
    impl<T: TokenProvider> CredentialProvider for TokenCredentialProvider<T> {
        type Credential = T::Credential;

        async fn get_credential(&self) -> Result<Arc<Self::Credential>> { panic!("STUB: not implemented") }
    }

    #[async_trait]
    pub(crate) trait TokenProvider: std::fmt::Debug + Send + Sync {
        type Credential: std::fmt::Debug + Send + Sync;

        async fn fetch_token(
            &self,
            client: &HttpClient,
            retry: &RetryConfig,
        ) -> Result<TemporaryToken<Arc<Self::Credential>>>;
    }
}

use crate::client::builder::HttpRequestBuilder;
#[cfg(any(feature = "aws-base", feature = "azure-base", feature = "gcp-base"))]
pub(crate) use cloud::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn client_test_config_from_map() {
        let allow_http = "true".to_string();
        let allow_invalid_certificates = "false".to_string();
        let connect_timeout = "90 seconds".to_string();
        let default_content_type = "object_store:fake_default_content_type".to_string();
        let http1_only = "true".to_string();
        let http2_only = "false".to_string();
        let http2_keep_alive_interval = "90 seconds".to_string();
        let http2_keep_alive_timeout = "91 seconds".to_string();
        let http2_keep_alive_while_idle = "92 seconds".to_string();
        let http2_max_frame_size = "1337".to_string();
        let no_system_certificates = "true".to_string();
        let pool_idle_timeout = "93 seconds".to_string();
        let pool_max_idle_per_host = "94".to_string();
        let proxy_url = "https://fake_proxy_url".to_string();
        let read_timeout = "45 seconds".to_string();
        let timeout = "95 seconds".to_string();
        let user_agent = "object_store:fake_user_agent".to_string();

        let options = HashMap::from([
            ("allow_http", allow_http.clone()),
            (
                "allow_invalid_certificates",
                allow_invalid_certificates.clone(),
            ),
            ("connect_timeout", connect_timeout.clone()),
            ("default_content_type", default_content_type.clone()),
            ("http1_only", http1_only.clone()),
            ("http2_only", http2_only.clone()),
            (
                "http2_keep_alive_interval",
                http2_keep_alive_interval.clone(),
            ),
            ("http2_keep_alive_timeout", http2_keep_alive_timeout.clone()),
            (
                "http2_keep_alive_while_idle",
                http2_keep_alive_while_idle.clone(),
            ),
            ("http2_max_frame_size", http2_max_frame_size.clone()),
            (
                "disable_system_certificates",
                no_system_certificates.clone(),
            ),
            ("pool_idle_timeout", pool_idle_timeout.clone()),
            ("pool_max_idle_per_host", pool_max_idle_per_host.clone()),
            ("proxy_url", proxy_url.clone()),
            ("read_timeout", read_timeout.clone()),
            ("timeout", timeout.clone()),
            ("user_agent", user_agent.clone()),
        ]);

        let builder = options
            .into_iter()
            .fold(ClientOptions::new(), |builder, (key, value)| {
                builder.with_config(key.parse().unwrap(), value)
            });

        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::AllowHttp)
                .unwrap(),
            allow_http
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::AllowInvalidCertificates)
                .unwrap(),
            allow_invalid_certificates
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::ConnectTimeout)
                .unwrap(),
            connect_timeout
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::DefaultContentType)
                .unwrap(),
            default_content_type
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::Http1Only)
                .unwrap(),
            http1_only
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::Http2Only)
                .unwrap(),
            http2_only
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::Http2KeepAliveInterval)
                .unwrap(),
            http2_keep_alive_interval
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::Http2KeepAliveTimeout)
                .unwrap(),
            http2_keep_alive_timeout
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::Http2KeepAliveWhileIdle)
                .unwrap(),
            http2_keep_alive_while_idle
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::Http2MaxFrameSize)
                .unwrap(),
            http2_max_frame_size
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::NoSystemCertificates)
                .unwrap(),
            no_system_certificates
        );

        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::PoolIdleTimeout)
                .unwrap(),
            pool_idle_timeout
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::PoolMaxIdlePerHost)
                .unwrap(),
            pool_max_idle_per_host
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::ProxyUrl)
                .unwrap(),
            proxy_url
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::ReadTimeout)
                .unwrap(),
            read_timeout
        );
        assert_eq!(
            builder.get_config_value(&ClientConfigKey::Timeout).unwrap(),
            timeout
        );
        assert_eq!(
            builder
                .get_config_value(&ClientConfigKey::UserAgent)
                .unwrap(),
            user_agent
        );
    }

    #[tokio::test]
    #[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
    async fn test_custom_dns_resolver() {
        use crate::client::mock_server::MockServer;
        use std::net::{IpAddr, Ipv4Addr};
        use std::sync::atomic::{AtomicUsize, Ordering};

        #[derive(Debug, Default)]
        struct CountingResolver(AtomicUsize);

        impl DnsResolver for CountingResolver {
            fn resolve(&self, host: &str) -> DnsFuture {
                assert_eq!(host, "localhost");
                self.0.fetch_add(1, Ordering::SeqCst);
                Box::pin(async { Ok(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]) })
            }
        }

        let server = MockServer::new().await;
        server.push(::http::Response::new("hello".to_string()));

        let resolver = Arc::new(CountingResolver::default());
        let client = ClientOptions::new()
            .with_allow_http(true)
            .with_dns_resolver(Arc::clone(&resolver) as Arc<dyn DnsResolver>)
            .client()
            .unwrap();

        let parsed = url::Url::parse(server.url()).unwrap();
        let url = format!("http://localhost:{}/", parsed.port().unwrap());
        let resp = client.get(url).send().await.unwrap();
        assert!(resp.status().is_success());
        assert_eq!(resolver.0.load(Ordering::SeqCst), 1);
    }
}
