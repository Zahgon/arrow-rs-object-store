
use std::sync::Arc;

use async_trait::async_trait;
use futures_util::stream::BoxStream;
use futures_util::{StreamExt, TryStreamExt};
use itertools::Itertools;
use url::Url;

use crate::client::get::GetClientExt;
use crate::client::header::get_etag;
use crate::client::{HttpConnector, http_connector};
use crate::http::client::Client;
use crate::path::Path;
use crate::{
    ClientConfigKey, ClientOptions, CopyMode, CopyOptions, GetOptions, GetResult, ListResult,
    MultipartUpload, ObjectMeta, ObjectStore, PutMode, PutMultipartOptions, PutOptions, PutPayload,
    PutResult, Result, RetryConfig,
};

mod client;

const STORE: &str = "HTTP";

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Must specify a URL")]
    MissingUrl,

    #[error("Unable parse source url. Url: {}, Error: {}", url, source)]
    UnableToParseUrl {
        source: url::ParseError,
        url: String,
    },

    #[error("Unable to extract metadata from headers: {}", source)]
    Metadata {
        source: crate::client::header::Error,
    },
}

impl From<Error> for crate::Error {
    fn from(err: Error) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct HttpStore {
    client: Arc<Client>,
}

impl std::fmt::Display for HttpStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

#[async_trait]
impl ObjectStore for HttpStore {
    async fn put_opts(
        &self,
        location: &Path,
        payload: PutPayload,
        opts: PutOptions,
    ) -> Result<PutResult> { panic!("STUB: not implemented") }

    async fn put_multipart_opts(
        &self,
        _location: &Path,
        _opts: PutMultipartOptions,
    ) -> Result<Box<dyn MultipartUpload>> { panic!("STUB: not implemented") }

    async fn get_opts(&self, location: &Path, options: GetOptions) -> Result<GetResult> { panic!("STUB: not implemented") }

    fn delete_stream(
        &self,
        locations: BoxStream<'static, Result<Path>>,
    ) -> BoxStream<'static, Result<Path>> { panic!("STUB: not implemented") }

    fn list(&self, prefix: Option<&Path>) -> BoxStream<'static, Result<ObjectMeta>> { panic!("STUB: not implemented") }

    async fn list_with_delimiter(&self, prefix: Option<&Path>) -> Result<ListResult> { panic!("STUB: not implemented") }

    async fn copy_opts(&self, from: &Path, to: &Path, options: CopyOptions) -> Result<()> { panic!("STUB: not implemented") }
}

#[derive(Debug, Default, Clone)]
pub struct HttpBuilder {
    url: Option<String>,
    client_options: ClientOptions,
    retry_config: RetryConfig,
    http_connector: Option<Arc<dyn HttpConnector>>,
}

impl HttpBuilder {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn with_url(mut self, url: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_retry(mut self, retry_config: RetryConfig) -> Self { panic!("STUB: not implemented") }

    pub fn with_config(mut self, key: ClientConfigKey, value: impl Into<String>) -> Self { panic!("STUB: not implemented") }

    pub fn with_client_options(mut self, options: ClientOptions) -> Self { panic!("STUB: not implemented") }

    pub fn with_http_connector<C: HttpConnector>(mut self, connector: C) -> Self { panic!("STUB: not implemented") }

    pub fn build(self) -> Result<HttpStore> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use crate::integration::*;
    use crate::tests::*;

    use super::*;

    #[tokio::test]
    async fn http_test() {
        maybe_skip_integration!();
        let url = std::env::var("HTTP_URL").expect("HTTP_URL must be set");
        let options = ClientOptions::new().with_allow_http(true);
        
        let integration = HttpBuilder::new()
            .with_url(url)
            .with_client_options(options)
            .with_http_connector(MarkerHttpConnector::default())
            .build()
            .unwrap();

        put_get_delete_list(&integration).await;
        list_uses_directories_correctly(&integration).await;
        list_with_delimiter(&integration).await;
        rename_and_copy(&integration).await;
        copy_if_not_exists(&integration).await;
        response_extensions(&integration, false).await;
    }
}
