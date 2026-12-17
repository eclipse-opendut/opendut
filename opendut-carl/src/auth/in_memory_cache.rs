use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, RwLock};

#[derive(thiserror::Error, Debug)]
pub enum CacheError {
    #[error("Could not acquire Write Lock: {0}")]
    WriteLockFailed(String),
    #[error("Could not acquire Read Lock: {0}")]
    ReadLockFailed(String),
}

#[derive(Debug, Default)]
pub struct CustomInMemoryCache<K, V> {
    cache: Arc<RwLock<HashMap<K, V>>>
}

impl<K, V> Clone for CustomInMemoryCache<K, V> {
    fn clone(&self) -> Self {
        CustomInMemoryCache { cache: Arc::clone(&self.cache) }
    }
}

impl<K, V> CustomInMemoryCache<K, V>
where
    K: Eq + Hash + Clone,
    V: Clone,
{
    /// Creates a new cache.
    pub fn new() -> Self {
        CustomInMemoryCache {
            cache: Arc::new(RwLock::new(HashMap::new()))
        }
    }

    /// Inserts a key-value pair into the cache.
    #[cfg(test)]
    pub fn insert(&self, key: K, value: V) -> Result<(), CacheError> {
        match self.cache.write() {
            Ok(mut write_lock) => {
                write_lock.insert(key, value);
                Ok(())
            }
            Err(error) => {
                Err(CacheError::WriteLockFailed(error.to_string()))
            }
        }
    }

    /// Retrieves a value by key.
    pub fn get(&self, key: &K) -> Result<Option<V>, CacheError> {
        match self.cache.read() {
            Ok(read_lock) => {
                Ok(read_lock.get(key).cloned())
            }
            Err(error) => {
                Err(CacheError::ReadLockFailed(error.to_string()))
            }
        }
    }

    pub fn replace_all(&self, values: HashMap<K, V>) -> Result<(), CacheError> {
        match self.cache.write() {
            Ok(mut write_lock) => {
                *write_lock = values;
                Ok(())
            }
            Err(error) => {
                Err(CacheError::WriteLockFailed(error.to_string()))
            }
        }
    }

}
