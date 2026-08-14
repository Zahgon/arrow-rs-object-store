
use crate::list::{PaginatedListOptions, PaginatedListStore};
use crate::multipart::MultipartStore;
use crate::path::Path;
use crate::{
    Attribute, Attributes, DynObjectStore, Error, GetOptions, GetRange, MultipartUpload,
    ObjectStore, ObjectStoreExt, PutMode, PutMultipartOptions, PutPayload, UpdateVersion,
    WriteMultipart,
};
use bytes::Bytes;
use futures_util::stream::FuturesUnordered;
use futures_util::{StreamExt, TryStreamExt};
use rand::{RngExt, rng};
use std::collections::HashSet;
use std::slice;

pub(crate) async fn flatten_list_stream(
    storage: &DynObjectStore,
    prefix: Option<&Path>,
) -> crate::Result<Vec<Path>> { panic!("STUB: not implemented") }

pub async fn put_get_delete_list(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn put_get_attributes(integration: &dyn ObjectStore) { panic!("STUB: not implemented") }

pub async fn get_opts(storage: &dyn ObjectStore) { panic!("STUB: not implemented") }

pub async fn put_opts(storage: &dyn ObjectStore, supports_update: bool) { panic!("STUB: not implemented") }

fn get_chunk(chunk_length: usize) -> Bytes { panic!("STUB: not implemented") }

fn get_chunks(chunk_length: usize, num_chunks: usize) -> Vec<Bytes> { panic!("STUB: not implemented") }

pub async fn stream_get(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn list_uses_directories_correctly(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn list_with_delimiter(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn get_nonexistent_object(
    storage: &DynObjectStore,
    location: Option<Path>,
) -> crate::Result<Bytes> { panic!("STUB: not implemented") }

pub async fn rename_and_copy(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn copy_if_not_exists(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn copy_rename_nonexistent_object(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn multipart(storage: &dyn ObjectStore, multipart: &dyn MultipartStore) { panic!("STUB: not implemented") }

pub async fn multipart_with_opts(storage: &dyn ObjectStore, multipart: &dyn MultipartStore) { panic!("STUB: not implemented") }

pub async fn multipart_put_part_out_of_order(
    storage: &dyn ObjectStore,
    multipart: &dyn MultipartStore,
) { panic!("STUB: not implemented") }

async fn delete_fixtures(storage: &DynObjectStore) { panic!("STUB: not implemented") }

pub async fn multipart_race_condition(storage: &dyn ObjectStore, last_writer_wins: bool) { panic!("STUB: not implemented") }

pub async fn multipart_out_of_order(storage: &dyn ObjectStore) { panic!("STUB: not implemented") }

pub async fn list_paginated(storage: &dyn ObjectStore, list: &dyn PaginatedListStore) { panic!("STUB: not implemented") }

pub async fn list_with_offset_exclusivity(storage: &DynObjectStore) { panic!("STUB: not implemented") }

#[cfg(all(
    feature = "reqwest",
    not(all(target_arch = "wasm32", target_os = "wasi"))
))]
mod marker {
    use super::*;
    use crate::ClientOptions;
    use crate::client::{
        HttpClient, HttpConnector, HttpError, HttpRequest, HttpResponse, HttpService,
        ReqwestConnector,
    };
    use async_trait::async_trait;

    #[derive(Clone, Debug, PartialEq)]
    struct Marker;

    #[derive(Debug)]
    struct MarkerService(HttpClient);

    #[async_trait]
    impl HttpService for MarkerService {
        async fn call(&self, req: HttpRequest) -> Result<HttpResponse, HttpError> { panic!("STUB: not implemented") }
    }

    #[derive(Debug, Default)]
    pub struct MarkerHttpConnector(ReqwestConnector);

    impl HttpConnector for MarkerHttpConnector {
        fn connect(&self, options: &ClientOptions) -> crate::Result<HttpClient> { panic!("STUB: not implemented") }
    }

    pub async fn response_extensions(storage: &DynObjectStore, test_multipart: bool) { panic!("STUB: not implemented") }
}

#[cfg(all(
    feature = "reqwest",
    not(all(target_arch = "wasm32", target_os = "wasi"))
))]
pub use marker::{MarkerHttpConnector, response_extensions};
