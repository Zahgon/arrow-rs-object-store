
use crate::client::{HttpError, HttpErrorKind};
use crate::{PutPayload, collect_bytes};
use bytes::Bytes;
use futures_util::StreamExt;
use futures_util::stream::BoxStream;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full};
use hyper::body::{Body, Frame, SizeHint};
use std::pin::Pin;
use std::task::{Context, Poll};

pub type HttpRequest = http::Request<HttpRequestBody>;

#[derive(Debug, Clone)]
pub struct HttpRequestBody(Inner);

impl HttpRequestBody {
    
    pub fn empty() -> Self { panic!("STUB: not implemented") }

    #[cfg(all(feature = "reqwest", not(target_arch = "wasm32")))]
    pub(crate) fn into_reqwest(self) -> reqwest::Body { panic!("STUB: not implemented") }

    #[cfg(all(feature = "reqwest", target_arch = "wasm32", target_os = "unknown"))]
    pub(crate) fn into_reqwest(self) -> reqwest::Body { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn content_length(&self) -> usize { panic!("STUB: not implemented") }

    pub fn as_bytes(&self) -> Option<&Bytes> { panic!("STUB: not implemented") }
}

impl From<Bytes> for HttpRequestBody {
    fn from(value: Bytes) -> Self { panic!("STUB: not implemented") }
}

impl From<Vec<u8>> for HttpRequestBody {
    fn from(value: Vec<u8>) -> Self { panic!("STUB: not implemented") }
}

impl From<String> for HttpRequestBody {
    fn from(value: String) -> Self { panic!("STUB: not implemented") }
}

impl From<PutPayload> for HttpRequestBody {
    fn from(value: PutPayload) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone)]
enum Inner {
    Bytes(Bytes),
    PutPayload(usize, PutPayload),
}

impl Body for HttpRequestBody {
    type Data = Bytes;
    type Error = HttpError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> { panic!("STUB: not implemented") }

    fn is_end_stream(&self) -> bool { panic!("STUB: not implemented") }

    fn size_hint(&self) -> SizeHint { panic!("STUB: not implemented") }
}

pub type HttpResponse = http::Response<HttpResponseBody>;

#[derive(Debug)]
pub struct HttpResponseBody(BoxBody<Bytes, HttpError>);

impl HttpResponseBody {
    
    pub fn new<B>(body: B) -> Self
    where
        B: Body<Data = Bytes, Error = HttpError> + Send + Sync + 'static,
    { panic!("STUB: not implemented") }

    pub async fn bytes(self) -> Result<Bytes, HttpError> { panic!("STUB: not implemented") }

    pub fn bytes_stream(self) -> BoxStream<'static, Result<Bytes, HttpError>> { panic!("STUB: not implemented") }

    pub(crate) async fn text(self) -> Result<String, HttpError> { panic!("STUB: not implemented") }

    #[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
    pub(crate) async fn json<B: serde::de::DeserializeOwned>(self) -> Result<B, HttpError> { panic!("STUB: not implemented") }
}

impl Body for HttpResponseBody {
    type Data = Bytes;
    type Error = HttpError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> { panic!("STUB: not implemented") }

    fn is_end_stream(&self) -> bool { panic!("STUB: not implemented") }

    fn size_hint(&self) -> SizeHint { panic!("STUB: not implemented") }
}

impl From<Bytes> for HttpResponseBody {
    fn from(value: Bytes) -> Self { panic!("STUB: not implemented") }
}

impl From<Vec<u8>> for HttpResponseBody {
    fn from(value: Vec<u8>) -> Self { panic!("STUB: not implemented") }
}

impl From<String> for HttpResponseBody {
    fn from(value: String) -> Self { panic!("STUB: not implemented") }
}
