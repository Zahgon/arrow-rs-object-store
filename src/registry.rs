
use crate::path::{InvalidPart, Path, PathPart};
use crate::{ObjectStore, parse_url_opts};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use url::Url;

pub trait ObjectStoreRegistry: Send + Sync + std::fmt::Debug + 'static {
    
    fn register(&self, url: Url, store: Arc<dyn ObjectStore>) -> Option<Arc<dyn ObjectStore>>;

    fn resolve(&self, url: &Url) -> crate::Result<(Arc<dyn ObjectStore>, Path)>;

    fn deregister(&self, url: &Url) -> Option<Arc<dyn ObjectStore>> { panic!("STUB: not implemented") }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
enum Error {
    #[error("ObjectStore not found")]
    NotFound,

    #[error("Error parsing URL path segment")]
    InvalidPart(#[from] InvalidPart),
}

impl From<Error> for crate::Error {
    fn from(value: Error) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Default)]
pub struct DefaultObjectStoreRegistry {
    
    map: RwLock<HashMap<String, PathEntry>>,
}

#[derive(Debug, Default)]
struct PathEntry {
    
    store: Option<Arc<dyn ObjectStore>>,
    
    children: HashMap<String, Self>,
}

impl PathEntry {
    
    fn lookup(&self, to_resolve: &Url) -> Option<(&Arc<dyn ObjectStore>, usize)> { panic!("STUB: not implemented") }

    fn remove(&mut self, segments: &[&str]) -> Option<Arc<dyn ObjectStore>> { panic!("STUB: not implemented") }
}

impl DefaultObjectStoreRegistry {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }
}

impl ObjectStoreRegistry for DefaultObjectStoreRegistry {
    fn register(&self, url: Url, store: Arc<dyn ObjectStore>) -> Option<Arc<dyn ObjectStore>> { panic!("STUB: not implemented") }

    fn resolve(&self, to_resolve: &Url) -> crate::Result<(Arc<dyn ObjectStore>, Path)> { panic!("STUB: not implemented") }

    fn deregister(&self, url: &Url) -> Option<Arc<dyn ObjectStore>> { panic!("STUB: not implemented") }
}

fn url_key(url: &Url) -> &str { panic!("STUB: not implemented") }

fn path_segments(s: &str) -> impl Iterator<Item = &str> {
    s.split('/').filter(|x| !x.is_empty())
}

fn num_segments(s: &str) -> usize { panic!("STUB: not implemented") }

fn path_suffix(url: &Url, depth: usize) -> Result<Path, Error> { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::InMemory;
    use crate::prefix::PrefixStore;

    #[test]
    fn test_num_segments() {
        assert_eq!(num_segments(""), 0);
        assert_eq!(num_segments("/"), 0);
        assert_eq!(num_segments("/banana"), 1);
        assert_eq!(num_segments("banana"), 1);
        assert_eq!(num_segments("/banana/crumble"), 2);
        assert_eq!(num_segments("banana/crumble"), 2);
    }

    #[test]
    fn test_default_registry() {
        let registry = DefaultObjectStoreRegistry::new();

        let banana_url = Url::parse("memory:///banana").unwrap();
        let (resolved, path) = registry.resolve(&banana_url).unwrap();
        assert_eq!(path.as_ref(), "banana");

        let url = Url::parse("memory:///").unwrap();
        let root = Arc::new(InMemory::new()) as Arc<dyn ObjectStore>;
        let replaced = registry.register(url, Arc::clone(&root)).unwrap();
        assert!(Arc::ptr_eq(&resolved, &replaced));

        let banana = Arc::new(PrefixStore::new(InMemory::new(), "banana")) as Arc<dyn ObjectStore>;
        assert!(
            registry
                .register(banana_url.clone(), Arc::clone(&banana))
                .is_none()
        );

        let (resolved, path) = registry.resolve(&banana_url).unwrap();
        assert_eq!(path.as_ref(), "");
        assert!(Arc::ptr_eq(&resolved, &banana));

        let apples_url = Url::parse("memory:///apples").unwrap();
        let apples = Arc::new(PrefixStore::new(InMemory::new(), "apples")) as Arc<dyn ObjectStore>;
        assert!(registry.register(apples_url, Arc::clone(&apples)).is_none());

        let (resolved, path) = registry.resolve(&banana_url).unwrap();
        assert_eq!(path.as_ref(), "");
        assert!(Arc::ptr_eq(&resolved, &banana));

        let banana_muffins_url = Url::parse("memory:///banana_muffins").unwrap();
        let (resolved, path) = registry.resolve(&banana_muffins_url).unwrap();
        assert_eq!(path.as_ref(), "banana_muffins");
        assert!(Arc::ptr_eq(&resolved, &root));

        let to_resolve = Url::parse("memory:///foo/banana").unwrap();
        let (resolved, path) = registry.resolve(&to_resolve).unwrap();
        assert_eq!(path.as_ref(), "foo/banana");
        assert!(Arc::ptr_eq(&resolved, &root));

        let nested_url = Url::parse("memory:///apples/bananas").unwrap();
        let nested =
            Arc::new(PrefixStore::new(InMemory::new(), "apples/bananas")) as Arc<dyn ObjectStore>;
        assert!(registry.register(nested_url, Arc::clone(&nested)).is_none());

        let to_resolve = Url::parse("memory:///apples/bananas/muffins/cupcakes").unwrap();
        let (resolved, path) = registry.resolve(&to_resolve).unwrap();
        assert_eq!(path.as_ref(), "muffins/cupcakes");
        assert!(Arc::ptr_eq(&resolved, &nested));

        let nested_url2 = Url::parse("memory:///1/2/3").unwrap();
        let nested2 = Arc::new(PrefixStore::new(InMemory::new(), "1/2/3")) as Arc<dyn ObjectStore>;
        assert!(
            registry
                .register(nested_url2, Arc::clone(&nested2))
                .is_none()
        );

        let to_resolve = Url::parse("memory:///1/2/3/4/5/6").unwrap();
        let (resolved, path) = registry.resolve(&to_resolve).unwrap();
        assert_eq!(path.as_ref(), "4/5/6");
        assert!(Arc::ptr_eq(&resolved, &nested2));

        let custom_scheme_url = Url::parse("custom:///").unwrap();
        let custom_scheme = Arc::new(InMemory::new()) as Arc<dyn ObjectStore>;
        assert!(
            registry
                .register(custom_scheme_url, Arc::clone(&custom_scheme))
                .is_none()
        );

        let to_resolve = Url::parse("custom:///6/7").unwrap();
        let (resolved, path) = registry.resolve(&to_resolve).unwrap();
        assert_eq!(path.as_ref(), "6/7");
        assert!(Arc::ptr_eq(&resolved, &custom_scheme));
    }

    #[test]
    fn test_deregister() {
        let registry = DefaultObjectStoreRegistry::new();
        let a = Arc::new(InMemory::new()) as Arc<dyn ObjectStore>;
        let b = Arc::new(InMemory::new()) as Arc<dyn ObjectStore>;

        let a_url = Url::parse("mock://bucket/a").unwrap();
        let b_url = Url::parse("mock://bucket/b").unwrap();
        registry.register(a_url.clone(), Arc::clone(&a));
        registry.register(b_url.clone(), Arc::clone(&b));

        let removed = registry.deregister(&a_url).unwrap();
        assert!(Arc::ptr_eq(&removed, &a));
        assert!(registry.resolve(&a_url).is_err());
        let (resolved, _) = registry.resolve(&b_url).unwrap();
        assert!(Arc::ptr_eq(&resolved, &b));

        assert!(registry.deregister(&a_url).is_none());
        
        assert!(
            registry
                .deregister(&Url::parse("mock://other/x").unwrap())
                .is_none()
        );
    }

    #[test]
    fn test_deregister_keeps_longer_prefix() {
        let registry = DefaultObjectStoreRegistry::new();
        let outer = Arc::new(InMemory::new()) as Arc<dyn ObjectStore>;
        let inner = Arc::new(InMemory::new()) as Arc<dyn ObjectStore>;
        let outer_url = Url::parse("mock://bucket/a").unwrap();
        let inner_url = Url::parse("mock://bucket/a/b").unwrap();
        registry.register(outer_url.clone(), Arc::clone(&outer));
        registry.register(inner_url.clone(), Arc::clone(&inner));

        assert!(Arc::ptr_eq(
            &registry.deregister(&outer_url).unwrap(),
            &outer
        ));
        let (resolved, path) = registry
            .resolve(&Url::parse("mock://bucket/a/b/x").unwrap())
            .unwrap();
        assert!(Arc::ptr_eq(&resolved, &inner));
        assert_eq!(path.as_ref(), "x");
    }
}
