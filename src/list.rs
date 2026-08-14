
use super::Result;
use crate::ListResult;
use async_trait::async_trait;
use std::borrow::Cow;

#[derive(Debug, Default, Clone)]
pub struct PaginatedListOptions {
    
    pub offset: Option<String>,

    pub delimiter: Option<Cow<'static, str>>,

    pub max_keys: Option<usize>,

    pub page_token: Option<String>,

    pub extensions: http::Extensions,
}

#[derive(Debug)]
pub struct PaginatedListResult {
    
    pub result: ListResult,
    
    pub page_token: Option<String>,
}

#[async_trait]
pub trait PaginatedListStore: Send + Sync + 'static {
    
    async fn list_paginated(
        &self,
        prefix: Option<&str>,
        opts: PaginatedListOptions,
    ) -> Result<PaginatedListResult>;
}
