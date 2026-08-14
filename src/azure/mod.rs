
use crate::{
    CopyMode, CopyOptions, Error, GetOptions, GetResult, ListResult, MultipartId, MultipartUpload,
    ObjectMeta, ObjectStore, PutMultipartOptions, PutOptions, PutPayload, PutResult, Result,
    UploadPart,
    multipart::{MultipartStore, PartId},
    path::Path,
    signer::Signer,
};
use async_trait::async_trait;
use futures_util::stream::{BoxStream, StreamExt, TryStreamExt};
use http::Method;
use std::fmt::Debug;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

use crate::client::get::GetClientExt;
use crate::client::list::{ListClient, ListClientExt};
use crate::client::{CredentialProvider, crypto_provider};
pub use credential::{AzureAccessKey, AzureAuthorizer, authority_hosts};

mod builder;
mod client;
mod credential;

pub type AzureCredentialProvider = Arc<dyn CredentialProvider<Credential = AzureCredential>>;
use crate::azure::client::AzureClient;
use crate::client::parts::Parts;
use crate::list::{PaginatedListOptions, PaginatedListResult, PaginatedListStore};
pub use builder::{AzureConfigKey, MicrosoftAzureBuilder, split_sas};
pub use credential::AzureCredential;

const STORE: &str = "MicrosoftAzure";

#[derive(Debug)]
pub struct MicrosoftAzure {
    client: Arc<AzureClient>,
}

impl MicrosoftAzure {
    
    pub fn credentials(&self) -> &AzureCredentialProvider { panic!("STUB: not implemented") }

    fn path_url(&self, path: &Path) -> Url { panic!("STUB: not implemented") }
}

impl std::fmt::Display for MicrosoftAzure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

#[async_trait]
impl ObjectStore for MicrosoftAzure {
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

    fn list(&self, prefix: Option<&Path>) -> BoxStream<'static, Result<ObjectMeta>> { panic!("STUB: not implemented") }

    fn list_with_offset(
        &self,
        prefix: Option<&Path>,
        offset: &Path,
    ) -> BoxStream<'static, Result<ObjectMeta>> { panic!("STUB: not implemented") }

    fn delete_stream(
        &self,
        locations: BoxStream<'static, Result<Path>>,
    ) -> BoxStream<'static, Result<Path>> { panic!("STUB: not implemented") }

    async fn list_with_delimiter(&self, prefix: Option<&Path>) -> Result<ListResult> { panic!("STUB: not implemented") }

    async fn copy_opts(&self, from: &Path, to: &Path, options: CopyOptions) -> Result<()> { panic!("STUB: not implemented") }
}

#[async_trait]
impl Signer for MicrosoftAzure {
    
    async fn signed_url(&self, method: Method, path: &Path, expires_in: Duration) -> Result<Url> { panic!("STUB: not implemented") }

    async fn signed_urls(
        &self,
        method: Method,
        paths: &[Path],
        expires_in: Duration,
    ) -> Result<Vec<Url>> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
struct AzureMultiPartUpload {
    part_idx: usize,
    state: Arc<UploadState>,
    opts: PutMultipartOptions,
}

#[derive(Debug)]
struct UploadState {
    location: Path,
    parts: Parts,
    client: Arc<AzureClient>,
}

#[async_trait]
impl MultipartUpload for AzureMultiPartUpload {
    fn put_part(&mut self, data: PutPayload) -> UploadPart { panic!("STUB: not implemented") }

    async fn complete(&mut self) -> Result<PutResult> { panic!("STUB: not implemented") }

    async fn abort(&mut self) -> Result<()> { panic!("STUB: not implemented") }
}

#[async_trait]
impl MultipartStore for MicrosoftAzure {
    
    async fn create_multipart(&self, _: &Path) -> Result<MultipartId> { panic!("STUB: not implemented") }

    async fn create_multipart_opts(
        &self,
        path: &Path,
        opts: PutMultipartOptions,
    ) -> Result<MultipartId> { panic!("STUB: not implemented") }

    async fn put_part(
        &self,
        path: &Path,
        _: &MultipartId,
        part_idx: usize,
        data: PutPayload,
    ) -> Result<PartId> { panic!("STUB: not implemented") }

    async fn complete_multipart(
        &self,
        path: &Path,
        _: &MultipartId,
        parts: Vec<PartId>,
    ) -> Result<PutResult> { panic!("STUB: not implemented") }

    async fn abort_multipart(&self, _: &Path, _: &MultipartId) -> Result<()> { panic!("STUB: not implemented") }
}

#[async_trait]
impl PaginatedListStore for MicrosoftAzure {
    async fn list_paginated(
        &self,
        prefix: Option<&str>,
        opts: PaginatedListOptions,
    ) -> Result<PaginatedListResult> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ObjectStoreExt;
    use crate::integration::*;
    use crate::tests::*;
    use crate::{Attribute, Attributes};
    use base64::Engine;
    use base64::prelude::BASE64_STANDARD;
    use bytes::Bytes;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(feature = "reqwest")]
    #[tokio::test]
    async fn azure_create_multipart_opts_rejects_attributes() {
        let integration = MicrosoftAzureBuilder::new()
            .with_container_name("test")
            .with_use_emulator(true)
            .build()
            .unwrap();
        let opts = PutMultipartOptions {
            attributes: Attributes::from_iter([(Attribute::Metadata("key".into()), "value")]),
            ..Default::default()
        };

        let err = integration
            .create_multipart_opts(&Path::from("test"), opts)
            .await
            .unwrap_err();

        assert!(matches!(err, Error::NotSupported { .. }));
    }

    #[tokio::test]
    async fn azure_blob_test() {
        maybe_skip_integration!();
        
        let integration = MicrosoftAzureBuilder::from_env()
            .with_http_connector(MarkerHttpConnector::default())
            .build()
            .unwrap();

        put_get_delete_list(&integration).await;
        list_with_offset_exclusivity(&integration).await;
        get_opts(&integration).await;
        list_uses_directories_correctly(&integration).await;
        list_with_delimiter(&integration).await;
        rename_and_copy(&integration).await;
        copy_if_not_exists(&integration).await;
        stream_get(&integration).await;
        put_opts(&integration, true).await;
        multipart(&integration, &integration).await;
        multipart_put_part_out_of_order(&integration, &integration).await;
        multipart_race_condition(&integration, false).await;
        multipart_out_of_order(&integration).await;
        signing(&integration).await;
        list_paginated(&integration, &integration).await;
        response_extensions(&integration, true).await;

        let validate = !integration.client.config().disable_tagging;
        tagging(
            Arc::new(MicrosoftAzure {
                client: Arc::clone(&integration.client),
            }),
            validate,
            |p| {
                let client = Arc::clone(&integration.client);
                async move { client.get_blob_tagging(&p).await }
            },
        )
        .await;

        if !integration.client.config().is_emulator {
            put_get_attributes(&integration).await;
        }
    }

    #[ignore = "Used for manual testing against a real Workspace Private Link Endpoint."]
    #[tokio::test]
    async fn azure_onelake_wspl_test() {
        maybe_skip_integration!();

        let url =
            std::env::var("AZURE_ONELAKE_URL").expect("Set AZURE_ONELAKE_URL to a WS-PL FQDN");
        let parsed = url::Url::parse(&url).unwrap();

        let path = match parsed.scheme() {
            "abfss" | "abfs" => {
                
                let segments: Vec<&str> = parsed.path_segments().unwrap().collect();
                Path::from(segments.join("/"))
            }
            _ => {
                
                let segments: Vec<&str> = parsed.path_segments().unwrap().collect();
                Path::from(segments[1..].join("/"))
            }
        };

        let store = MicrosoftAzureBuilder::new()
            .with_url(&url)
            .with_bearer_token_authorization(
                std::env::var("AZURE_STORAGE_TOKEN").expect("Set AZURE_STORAGE_TOKEN"),
            )
            .build()
            .unwrap();

        let data = Bytes::from("Hello OneLake WSPL");

        store.put(&path, data.clone().into()).await.unwrap();
        let result = store.get(&path).await.unwrap();
        let loaded = result.bytes().await.unwrap();
        assert_eq!(data, loaded);
        store.delete(&path).await.unwrap();
    }

    #[ignore = "Used for manual testing against a real storage account."]
    #[tokio::test]
    async fn azure_blob_cpk_test() {
        let base = MicrosoftAzureBuilder::from_env();
        let key = BASE64_STANDARD.encode([7_u8; 32]);
        let wrong_key = BASE64_STANDARD.encode([9_u8; 32]);

        let encrypted = base.clone().with_encryption_key(&key).build().unwrap();
        let unencrypted = base.clone().build().unwrap();
        let wrong = base.with_encryption_key(&wrong_key).build().unwrap();

        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = Path::from(format!("cpk-test-{suffix}.txt"));
        let copy_path = Path::from(format!("cpk-test-copy-{suffix}.txt"));
        let payload = Bytes::from("customer-provided-key");

        encrypted.put(&path, payload.clone().into()).await.unwrap();

        let loaded = encrypted.get(&path).await.unwrap().bytes().await.unwrap();
        assert_eq!(loaded, payload);

        let range = encrypted.get_range(&path, 9..17).await.unwrap();
        assert_eq!(range, Bytes::from("provided"));

        let meta = encrypted.head(&path).await.unwrap();
        assert_eq!(meta.size, payload.len() as u64);

        encrypted.copy(&path, &copy_path).await.unwrap();
        let copied = encrypted
            .get(&copy_path)
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap();
        assert_eq!(copied, payload);

        assert!(unencrypted.get(&path).await.is_err());
        assert!(wrong.get(&path).await.is_err());
        assert!(unencrypted.head(&path).await.is_err());
        assert!(wrong.get_range(&path, 0..8).await.is_err());
        assert!(unencrypted.get(&copy_path).await.is_err());
        assert!(wrong.get(&copy_path).await.is_err());
        let meta = encrypted.head(&copy_path).await.unwrap();
        assert_eq!(meta.size, payload.len() as u64);

        encrypted.delete(&copy_path).await.unwrap();
        encrypted.delete(&path).await.unwrap();
    }

    #[tokio::test]
    async fn azure_signed_url_rejects_cpk_configuration() {
        let store = MicrosoftAzureBuilder::new()
            .with_account("testaccount")
            .with_container_name("testcontainer")
            .with_access_key("Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==")
            .with_encryption_key(BASE64_STANDARD.encode([7_u8; 32]))
            .build()
            .unwrap();

        let err = store
            .signed_url(
                Method::GET,
                &Path::from("file.txt"),
                Duration::from_secs(60),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, crate::Error::NotSupported { .. }));
        assert!(err.to_string().contains("customer-provided keys"));

        let err = store
            .signed_urls(
                Method::GET,
                &[Path::from("file.txt")],
                Duration::from_secs(60),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, crate::Error::NotSupported { .. }));
        assert!(err.to_string().contains("customer-provided keys"));
    }

    #[ignore = "Used for manual testing against a real storage account."]
    #[tokio::test]
    async fn test_user_delegation_key() {
        let account = std::env::var("AZURE_ACCOUNT_NAME").unwrap();
        let container = std::env::var("AZURE_CONTAINER_NAME").unwrap();
        let client_id = std::env::var("AZURE_CLIENT_ID").unwrap();
        let client_secret = std::env::var("AZURE_CLIENT_SECRET").unwrap();
        let tenant_id = std::env::var("AZURE_TENANT_ID").unwrap();
        let integration = MicrosoftAzureBuilder::new()
            .with_account(account)
            .with_container_name(container)
            .with_client_id(client_id)
            .with_client_secret(client_secret)
            .with_tenant_id(&tenant_id)
            .build()
            .unwrap();

        let data = Bytes::from("hello world");
        let path = Path::from("file.txt");
        integration.put(&path, data.clone().into()).await.unwrap();

        let signed = integration
            .signed_url(Method::GET, &path, Duration::from_secs(60))
            .await
            .unwrap();

        let resp = reqwest::get(signed).await.unwrap();
        let loaded = resp.bytes().await.unwrap();

        assert_eq!(data, loaded);
    }

    #[test]
    fn azure_test_config_get_value() {
        let azure_client_id = "object_store:fake_access_key_id".to_string();
        let azure_storage_account_name = "object_store:fake_secret_key".to_string();
        let azure_storage_token = "object_store:fake_default_region".to_string();
        let builder = MicrosoftAzureBuilder::new()
            .with_config(AzureConfigKey::ClientId, &azure_client_id)
            .with_config(AzureConfigKey::AccountName, &azure_storage_account_name)
            .with_config(AzureConfigKey::Token, &azure_storage_token);

        assert_eq!(
            builder.get_config_value(&AzureConfigKey::ClientId).unwrap(),
            azure_client_id
        );
        assert_eq!(
            builder
                .get_config_value(&AzureConfigKey::AccountName)
                .unwrap(),
            azure_storage_account_name
        );
        assert_eq!(
            builder.get_config_value(&AzureConfigKey::Token).unwrap(),
            azure_storage_token
        );
    }
}
