
use crate::ObjectMeta;
use crate::path::Path;
use chrono::{DateTime, TimeZone, Utc};
use http::HeaderMap;
use http::header::{CONTENT_LENGTH, ETAG, LAST_MODIFIED};

#[derive(Debug, Copy, Clone)]

pub(crate) struct HeaderConfig {
    
    pub etag_required: bool,

    pub last_modified_required: bool,

    pub version_header: Option<&'static str>,

    pub user_defined_metadata_prefix: Option<&'static str>,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("ETag Header missing from response")]
    MissingEtag,

    #[error("Received header containing non-ASCII data")]
    BadHeader { source: http::header::ToStrError },

    #[error("Last-Modified Header missing from response")]
    MissingLastModified,

    #[error("Content-Length Header missing from response")]
    MissingContentLength,

    #[error("Invalid last modified '{}': {}", last_modified, source)]
    InvalidLastModified {
        last_modified: String,
        source: chrono::ParseError,
    },

    #[error("Invalid content length '{}': {}", content_length, source)]
    InvalidContentLength {
        content_length: String,
        source: std::num::ParseIntError,
    },
}

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
pub(crate) fn get_put_result(
    response: crate::client::HttpResponse,
    version: &str,
) -> Result<crate::PutResult, Error> { panic!("STUB: not implemented") }

#[cfg(any(feature = "aws-base", feature = "gcp-base", feature = "azure-base"))]
pub(crate) fn get_version(headers: &HeaderMap, version: &str) -> Result<Option<String>, Error> { panic!("STUB: not implemented") }

pub(crate) fn get_etag(headers: &HeaderMap) -> Result<String, Error> { panic!("STUB: not implemented") }

pub(crate) fn header_meta(
    location: &Path,
    headers: &HeaderMap,
    cfg: HeaderConfig,
) -> Result<ObjectMeta, Error> { panic!("STUB: not implemented") }
