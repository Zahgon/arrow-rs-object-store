
use crate::{Result, path::Path};
use async_trait::async_trait;
use http::Method;
use std::{fmt, time::Duration};
use url::Url;

#[async_trait]
pub trait Signer: Send + Sync + fmt::Debug + 'static {
    
    async fn signed_url(&self, method: Method, path: &Path, expires_in: Duration) -> Result<Url>;

    async fn signed_urls(
        &self,
        method: Method,
        paths: &[Path],
        expires_in: Duration,
    ) -> Result<Vec<Url>> { panic!("STUB: not implemented") }
}
