
use crate::ClientOptions;
#[cfg(feature = "reqwest")]
use crate::client::HttpResponseBody;
use crate::client::builder::{HttpRequestBuilder, RequestBuilderError};
use crate::client::{HttpRequest, HttpResponse};
use async_trait::async_trait;
use http::{Method, Uri};
#[cfg(feature = "reqwest")]
use http_body_util::BodyExt;
use std::error::Error;
use std::sync::Arc;
#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
use tokio::runtime::Handle;

#[derive(Debug, thiserror::Error)]
#[error("HTTP error: {source}")]
pub struct HttpError {
    kind: HttpErrorKind,
    #[source]
    source: Box<dyn Error + Send + Sync>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HttpErrorKind {
    
    Connect,
    
    Request,
    
    Timeout,
    
    Interrupted,
    
    Decode,
    
    Unknown,
}

impl HttpError {
    
    pub fn new<E>(kind: HttpErrorKind, e: E) -> Self
    where
        E: Error + Send + Sync + 'static,
    { panic!("STUB: not implemented") }

    #[inline]
    
    pub fn new_boxed(kind: HttpErrorKind, source: Box<dyn Error + Send + Sync>) -> Self { panic!("STUB: not implemented") }

    #[cfg(feature = "reqwest")]
    pub(crate) fn reqwest(e: reqwest::Error) -> Self { panic!("STUB: not implemented") }

    pub fn kind(&self) -> HttpErrorKind { panic!("STUB: not implemented") }
}

#[async_trait]
pub trait HttpService: std::fmt::Debug + Send + Sync + 'static {
    
    async fn call(&self, req: HttpRequest) -> Result<HttpResponse, HttpError>;
}

#[derive(Debug, Clone)]
pub struct HttpClient(Arc<dyn HttpService>);

impl HttpClient {
    
    pub fn new(service: impl HttpService + 'static) -> Self { panic!("STUB: not implemented") }

    pub async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> { panic!("STUB: not implemented") }

    #[allow(unused)]
    pub(crate) fn get<U>(&self, url: U) -> HttpRequestBuilder
    where
        U: TryInto<Uri>,
        U::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }

    #[allow(unused)]
    pub(crate) fn post<U>(&self, url: U) -> HttpRequestBuilder
    where
        U: TryInto<Uri>,
        U::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }

    #[allow(unused)]
    pub(crate) fn put<U>(&self, url: U) -> HttpRequestBuilder
    where
        U: TryInto<Uri>,
        U::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }

    #[allow(unused)]
    pub(crate) fn delete<U>(&self, url: U) -> HttpRequestBuilder
    where
        U: TryInto<Uri>,
        U::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }

    pub(crate) fn request<U>(&self, method: Method, url: U) -> HttpRequestBuilder
    where
        U: TryInto<Uri>,
        U::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }
}

#[async_trait]
#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
impl HttpService for reqwest::Client {
    async fn call(&self, req: HttpRequest) -> Result<HttpResponse, HttpError> { panic!("STUB: not implemented") }
}

#[async_trait]
#[cfg(all(feature = "reqwest", target_arch = "wasm32", target_os = "unknown"))]
impl HttpService for reqwest::Client {
    async fn call(&self, req: HttpRequest) -> Result<HttpResponse, HttpError> { panic!("STUB: not implemented") }
}

pub trait HttpConnector: std::fmt::Debug + Send + Sync + 'static {
    
    fn connect(&self, options: &ClientOptions) -> crate::Result<HttpClient>;
}

#[derive(Debug, Default)]
#[allow(missing_copy_implementations)]
#[cfg(all(
    feature = "reqwest",
    not(all(target_arch = "wasm32", target_os = "wasi"))
))]
pub struct ReqwestConnector {}

#[cfg(all(
    feature = "reqwest",
    not(all(target_arch = "wasm32", target_os = "wasi"))
))]
impl HttpConnector for ReqwestConnector {
    fn connect(&self, options: &ClientOptions) -> crate::Result<HttpClient> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
#[allow(missing_copy_implementations)]
#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
pub struct SpawnedReqwestConnector {
    runtime: Handle,
}

#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
impl SpawnedReqwestConnector {
    
    pub fn new(runtime: Handle) -> Self { panic!("STUB: not implemented") }
}

#[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
impl HttpConnector for SpawnedReqwestConnector {
    fn connect(&self, options: &ClientOptions) -> crate::Result<HttpClient> { panic!("STUB: not implemented") }
}

#[cfg(all(feature = "reqwest", target_arch = "wasm32", target_os = "wasi"))]
pub(crate) fn http_connector(
    custom: Option<Arc<dyn HttpConnector>>,
) -> crate::Result<Arc<dyn HttpConnector>> { panic!("STUB: not implemented") }

#[cfg(all(not(feature = "reqwest"), target_arch = "wasm32", target_os = "wasi"))]
pub(crate) fn http_connector(
    custom: Option<Arc<dyn HttpConnector>>,
) -> crate::Result<Arc<dyn HttpConnector>> { panic!("STUB: not implemented") }

#[cfg(all(
    feature = "reqwest",
    not(all(target_arch = "wasm32", target_os = "wasi"))
))]
pub(crate) fn http_connector(
    custom: Option<Arc<dyn HttpConnector>>,
) -> crate::Result<Arc<dyn HttpConnector>> { panic!("STUB: not implemented") }

#[cfg(all(
    not(feature = "reqwest"),
    not(all(target_arch = "wasm32", target_os = "wasi"))
))]
pub(crate) fn http_connector(
    custom: Option<Arc<dyn HttpConnector>>,
) -> crate::Result<Arc<dyn HttpConnector>> { panic!("STUB: not implemented") }
