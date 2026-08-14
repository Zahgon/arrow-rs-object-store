
use bytes::Bytes;
use futures_util::{StreamExt, TryStreamExt, stream::BoxStream};
use std::ops::Range;

use crate::multipart::{MultipartStore, PartId};
use crate::path::Path;
#[cfg(feature = "cloud-base")]
use crate::signer::Signer;
use crate::{
    CopyOptions, GetOptions, GetResult, ListResult, MultipartId, MultipartUpload, ObjectMeta,
    ObjectStore, PutMultipartOptions, PutOptions, PutPayload, PutResult, RenameOptions, Result,
};

#[derive(Debug, Clone)]
pub struct PrefixStore<T> {
    prefix: Path,
    inner: T,
}

impl<T> std::fmt::Display for PrefixStore<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl<T> PrefixStore<T> {
    
    pub fn new(store: T, prefix: impl Into<Path>) -> Self { panic!("STUB: not implemented") }

    fn full_path(&self, location: &Path) -> Path { panic!("STUB: not implemented") }

    fn strip_prefix(&self, path: Path) -> Path { panic!("STUB: not implemented") }

    fn strip_meta(&self, meta: ObjectMeta) -> ObjectMeta { panic!("STUB: not implemented") }
}

fn full_path(prefix: &Path, path: &Path) -> Path { panic!("STUB: not implemented") }

fn strip_prefix(prefix: &Path, path: Path) -> Path { panic!("STUB: not implemented") }

fn strip_meta(prefix: &Path, meta: ObjectMeta) -> ObjectMeta { panic!("STUB: not implemented") }

#[async_trait::async_trait]
#[deny(clippy::missing_trait_methods)]
impl<T: ObjectStore> ObjectStore for PrefixStore<T> {
    async fn put_opts(
        &self,
        location: &Path,
        payload: PutPayload,
        opts: PutOptions,
    ) -> Result<PutResult> { panic!("STUB: not implemented") }

    async fn put_multipart_opts(
        &self,
        location: &Path,
        opts: PutMultipartOptions,
    ) -> Result<Box<dyn MultipartUpload>> { panic!("STUB: not implemented") }

    async fn get_opts(&self, location: &Path, options: GetOptions) -> Result<GetResult> { panic!("STUB: not implemented") }

    async fn get_ranges(&self, location: &Path, ranges: &[Range<u64>]) -> Result<Vec<Bytes>> { panic!("STUB: not implemented") }

    fn delete_stream(
        &self,
        locations: BoxStream<'static, Result<Path>>,
    ) -> BoxStream<'static, Result<Path>> { panic!("STUB: not implemented") }

    fn list(&self, prefix: Option<&Path>) -> BoxStream<'static, Result<ObjectMeta>> { panic!("STUB: not implemented") }

    fn list_with_offset(
        &self,
        prefix: Option<&Path>,
        offset: &Path,
    ) -> BoxStream<'static, Result<ObjectMeta>> { panic!("STUB: not implemented") }

    async fn list_with_delimiter(&self, prefix: Option<&Path>) -> Result<ListResult> { panic!("STUB: not implemented") }

    async fn copy_opts(&self, from: &Path, to: &Path, options: CopyOptions) -> Result<()> { panic!("STUB: not implemented") }

    async fn rename_opts(&self, from: &Path, to: &Path, options: RenameOptions) -> Result<()> { panic!("STUB: not implemented") }
}

#[async_trait::async_trait]
impl<T: MultipartStore> MultipartStore for PrefixStore<T> {
    async fn create_multipart(&self, path: &Path) -> Result<MultipartId> { panic!("STUB: not implemented") }

    async fn create_multipart_opts(
        &self,
        path: &Path,
        opts: PutMultipartOptions,
    ) -> Result<MultipartId> { panic!("STUB: not implemented") }

    async fn put_part(
        &self,
        path: &Path,
        id: &MultipartId,
        part_idx: usize,
        data: PutPayload,
    ) -> Result<PartId> { panic!("STUB: not implemented") }

    async fn complete_multipart(
        &self,
        path: &Path,
        id: &MultipartId,
        parts: Vec<PartId>,
    ) -> Result<PutResult> { panic!("STUB: not implemented") }

    async fn abort_multipart(&self, path: &Path, id: &MultipartId) -> Result<()> { panic!("STUB: not implemented") }
}

#[cfg(feature = "cloud-base")]
#[async_trait::async_trait]
impl<T: Signer> Signer for PrefixStore<T> {
    async fn signed_url(
        &self,
        method: http::Method,
        path: &Path,
        expires_in: std::time::Duration,
    ) -> Result<url::Url> { panic!("STUB: not implemented") }

    async fn signed_urls(
        &self,
        method: http::Method,
        paths: &[Path],
        expires_in: std::time::Duration,
    ) -> Result<Vec<url::Url>> { panic!("STUB: not implemented") }
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
mod tests {
    use std::slice;

    use super::*;
    use crate::local::LocalFileSystem;
    use crate::memory::InMemory;
    use crate::{ObjectStoreExt, integration::*};

    use tempfile::TempDir;

    #[tokio::test]
    async fn prefix_test() {
        let root = TempDir::new().unwrap();
        let inner = LocalFileSystem::new_with_prefix(root.path()).unwrap();
        let integration = PrefixStore::new(inner, "prefix");

        put_get_delete_list(&integration).await;
        get_opts(&integration).await;
        list_uses_directories_correctly(&integration).await;
        list_with_delimiter(&integration).await;
        rename_and_copy(&integration).await;
        copy_if_not_exists(&integration).await;
        stream_get(&integration).await;
    }

    #[tokio::test]
    async fn prefix_test_applies_prefix() {
        let tmpdir = TempDir::new().unwrap();
        let local = LocalFileSystem::new_with_prefix(tmpdir.path()).unwrap();

        let location = Path::from("prefix/test_file.json");
        let data = Bytes::from("arbitrary data");

        local.put(&location, data.clone().into()).await.unwrap();

        let prefix = PrefixStore::new(local, "prefix");
        let location_prefix = Path::from("test_file.json");

        let content_list = flatten_list_stream(&prefix, None).await.unwrap();
        assert_eq!(content_list, slice::from_ref(&location_prefix));

        let root = Path::from("/");
        let content_list = flatten_list_stream(&prefix, Some(&root)).await.unwrap();
        assert_eq!(content_list, slice::from_ref(&location_prefix));

        let read_data = prefix
            .get(&location_prefix)
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap();
        assert_eq!(&*read_data, data);

        let target_prefix = Path::from("/test_written.json");
        prefix
            .put(&target_prefix, data.clone().into())
            .await
            .unwrap();

        prefix.delete(&location_prefix).await.unwrap();

        let local = LocalFileSystem::new_with_prefix(tmpdir.path()).unwrap();

        let err = local.get(&location).await.unwrap_err();
        assert!(matches!(err, crate::Error::NotFound { .. }), "{}", err);

        let location = Path::from("prefix/test_written.json");
        let read_data = local.get(&location).await.unwrap().bytes().await.unwrap();
        assert_eq!(&*read_data, data)
    }

    #[tokio::test]
    async fn prefix_head_get_strip_prefix() {
        let store = PrefixStore::new(InMemory::new(), "prefix");
        let path = Path::from("test_file");
        store.put(&path, "data".into()).await.unwrap();

        let head = store.head(&path).await.unwrap();
        assert_eq!(head.location, path);
        let get = store.get(&path).await.unwrap();
        assert_eq!(get.meta.location, path);

        store.get(&head.location).await.unwrap();
    }

    #[test]
    fn strip_meta_preserves_version_and_etag() {
        let prefix = Path::from("prefix");
        let meta = ObjectMeta {
            location: Path::from("prefix/foo"),
            last_modified: chrono::DateTime::from_timestamp(1_700_000_000, 0).unwrap(),
            size: 42,
            e_tag: Some("etag-value".to_string()),
            version: Some("version-value".to_string()),
        };

        let ObjectMeta {
            location,
            last_modified,
            size,
            e_tag,
            version,
        } = strip_meta(&prefix, meta.clone());

        assert_eq!(location, Path::from("foo"));
        assert_eq!(last_modified, meta.last_modified);
        assert_eq!(size, meta.size);
        assert_eq!(e_tag, meta.e_tag);
        assert_eq!(version, meta.version);
    }

    #[tokio::test]
    async fn prefix_multipart() {
        let store = PrefixStore::new(InMemory::new(), "prefix");

        multipart(&store, &store).await;
        multipart_with_opts(&store, &store).await;
        multipart_put_part_out_of_order(&store, &store).await;
        multipart_out_of_order(&store).await;
        multipart_race_condition(&store, true).await;
    }

    #[cfg(feature = "cloud-base")]
    #[tokio::test]
    async fn signer() {
        #[derive(Debug)]
        struct Foo;

        #[async_trait::async_trait]
        impl Signer for Foo {
            async fn signed_url(
                &self,
                method: http::Method,
                path: &Path,
                _expires_in: std::time::Duration,
            ) -> Result<url::Url> {
                Ok(url::Url::parse(&format!("ex:{path}?method={method}")).unwrap())
            }
        }

        assert_eq!(
            PrefixStore::new(Foo, "prefix")
                .signed_url(
                    http::Method::GET,
                    &"foo".into(),
                    std::time::Duration::from_secs(1)
                )
                .await
                .unwrap(),
            url::Url::parse("ex:prefix/foo?method=GET").unwrap()
        );
        assert_eq!(
            PrefixStore::new(Foo, "prefix")
                .signed_urls(
                    http::Method::GET,
                    &["foo".into()],
                    std::time::Duration::from_secs(1)
                )
                .await
                .unwrap(),
            vec![url::Url::parse("ex:prefix/foo?method=GET").unwrap()]
        );
    }
}
