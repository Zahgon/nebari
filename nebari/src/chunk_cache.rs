use std::{any::Any, sync::Arc};

use lru::LruCache;
use parking_lot::Mutex;

use crate::ArcBytes;

#[derive(Clone, Debug)]
#[must_use]
pub struct ChunkCache {
    max_block_length: usize,
    cache: Arc<Mutex<LruCache<ChunkKey, CacheEntry>>>,
}

pub trait AnySendSync: Any + Send + Sync {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T> AnySendSync for T
where
    T: Any + Send + Sync,
{
    fn as_any(&self) -> &dyn Any { panic!("STUB: not implemented") }

    fn as_any_mut(&mut self) -> &mut dyn Any { panic!("STUB: not implemented") }
}

#[derive(Hash, Eq, PartialEq, Debug)]
pub struct ChunkKey {
    position: u64,
    file_id: u64,
}

impl ChunkCache {
    
    pub fn new(capacity: usize, max_chunk_length: usize) -> Self { panic!("STUB: not implemented") }

    #[must_use]
    pub const fn max_chunk_size(&self) -> usize {
        self.max_block_length
    }

    pub fn insert(&self, file_id: u64, position: u64, buffer: ArcBytes<'static>) { panic!("STUB: not implemented") }

    pub fn replace_with_decoded<T: AnySendSync + 'static>(
        &self,
        file_id: u64,
        position: u64,
        value: T,
    ) { panic!("STUB: not implemented") }

    #[must_use]
    pub fn get(&self, file_id: u64, position: u64) -> Option<CacheEntry> { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub enum CacheEntry {
    
    ArcBytes(ArcBytes<'static>),
    
    Decoded(Arc<dyn AnySendSync>),
}
