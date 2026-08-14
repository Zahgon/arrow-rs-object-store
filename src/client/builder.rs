
use crate::client::{HttpClient, HttpError, HttpErrorKind, HttpRequest, HttpRequestBody};
use http::header::{InvalidHeaderName, InvalidHeaderValue};
use http::uri::InvalidUri;
use http::{HeaderName, HeaderValue, Method, Uri};

#[derive(Debug, thiserror::Error)]
pub(crate) enum RequestBuilderError {
    #[error("Invalid URI")]
    InvalidUri(#[from] InvalidUri),

    #[error("Invalid Header Value")]
    InvalidHeaderValue(#[from] InvalidHeaderValue),

    #[error("Invalid Header Name")]
    InvalidHeaderName(#[from] InvalidHeaderName),

    #[error("JSON serialization error")]
    SerdeJson(#[from] serde_json::Error),

    #[error("URL serialization error")]
    SerdeUrl(#[from] serde_urlencoded::ser::Error),
}

impl From<RequestBuilderError> for HttpError {
    fn from(value: RequestBuilderError) -> Self { panic!("STUB: not implemented") }
}

impl From<std::convert::Infallible> for RequestBuilderError {
    fn from(value: std::convert::Infallible) -> Self { panic!("STUB: not implemented") }
}

pub(crate) struct HttpRequestBuilder {
    client: HttpClient,
    request: Result<HttpRequest, RequestBuilderError>,
}

impl HttpRequestBuilder {
    pub(crate) fn new(client: HttpClient) -> Self { panic!("STUB: not implemented") }

    #[cfg(any(feature = "aws-base", feature = "azure-base"))]
    pub(crate) fn from_parts(client: HttpClient, request: HttpRequest) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn method(mut self, method: Method) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn uri<U>(mut self, url: U) -> Self
    where
        U: TryInto<Uri>,
        U::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }

    pub(crate) fn extensions(mut self, extensions: ::http::Extensions) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn header<K, V>(mut self, name: K, value: V) -> Self
    where
        K: TryInto<HeaderName>,
        K::Error: Into<RequestBuilderError>,
        V: TryInto<HeaderValue>,
        V::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }

    #[cfg(feature = "aws-base")]
    pub(crate) fn headers(mut self, headers: http::HeaderMap) -> Self { panic!("STUB: not implemented") }

    #[cfg(any(feature = "gcp-base", feature = "azure-base"))]
    pub(crate) fn sensitive_header<K, V>(mut self, name: K, value: V) -> Self
    where
        K: TryInto<HeaderName>,
        K::Error: Into<RequestBuilderError>,
        V: TryInto<HeaderValue>,
        V::Error: Into<RequestBuilderError>,
    { panic!("STUB: not implemented") }

    #[cfg(feature = "gcp-base")]
    pub(crate) fn bearer_auth(self, token: &str) -> Self { panic!("STUB: not implemented") }

    #[cfg(feature = "gcp-base")]
    pub(crate) fn json<S: serde::Serialize>(mut self, s: S) -> Self { panic!("STUB: not implemented") }

    #[cfg(any(
        test,
        feature = "aws-base",
        feature = "gcp-base",
        feature = "azure-base"
    ))]
    pub(crate) fn query<T: serde::Serialize + ?Sized>(mut self, query: &T) -> Self { panic!("STUB: not implemented") }

    #[cfg(any(feature = "gcp-base", feature = "azure-base"))]
    pub(crate) fn form<T: serde::Serialize>(mut self, form: T) -> Self { panic!("STUB: not implemented") }

    #[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
    pub(crate) fn body(mut self, b: impl Into<HttpRequestBody>) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn into_parts(self) -> (HttpClient, Result<HttpRequest, RequestBuilderError>) { panic!("STUB: not implemented") }
}

#[cfg(any(test, feature = "azure-base"))]
pub(crate) fn add_query_pairs<I, K, V>(uri: &mut Uri, query_pairs: I)
where
    I: IntoIterator,
    I::Item: std::borrow::Borrow<(K, V)>,
    K: AsRef<str>,
    V: AsRef<str>,
{ panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_query_pairs() {
        let mut uri = Uri::from_static("https://foo@example.com/bananas");

        add_query_pairs(&mut uri, [("foo", "1")]);
        assert_eq!(uri.to_string(), "https://foo@example.com/bananas?foo=1");

        add_query_pairs(&mut uri, [("bingo", "foo"), ("auth", "test")]);
        assert_eq!(
            uri.to_string(),
            "https://foo@example.com/bananas?foo=1&bingo=foo&auth=test"
        );

        add_query_pairs(&mut uri, [("t1", "funky shenanigans"), ("a", "😀")]);
        assert_eq!(
            uri.to_string(),
            "https://foo@example.com/bananas?foo=1&bingo=foo&auth=test&t1=funky+shenanigans&a=%F0%9F%98%80"
        );
    }

    #[test]
    fn test_add_query_pairs_no_path() {
        let mut uri = Uri::from_static("https://foo@example.com");
        add_query_pairs(&mut uri, [("foo", "1")]);
        assert_eq!(uri.to_string(), "https://foo@example.com/?foo=1");
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_request_builder_query() {
        let client = HttpClient::new(reqwest::Client::new());
        assert_request_uri(
            HttpRequestBuilder::new(client.clone()).uri("http://example.com/bananas"),
            "http://example.com/bananas",
        );

        assert_request_uri(
            HttpRequestBuilder::new(client.clone())
                .uri("http://example.com/bananas")
                .query(&[("foo", "1")]),
            "http://example.com/bananas?foo=1",
        );

        assert_request_uri(
            HttpRequestBuilder::new(client.clone())
                .uri("http://example.com")
                .query(&[("foo", "1")]),
            "http://example.com/?foo=1",
        );
    }

    fn assert_request_uri(builder: HttpRequestBuilder, expected: &str) {
        assert_eq!(builder.into_parts().1.unwrap().uri().to_string(), expected)
    }
}
