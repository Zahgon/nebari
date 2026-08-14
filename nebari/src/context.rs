use std::sync::Arc;

use crate::{io::FileManager, vault::AnyVault, ChunkCache, Vault};

#[derive(Default, Debug, Clone)]
#[must_use]
pub struct Context<M: FileManager> {
    
    pub file_manager: M,
    
    pub(crate) vault: Option<Arc<dyn AnyVault>>,
    
    pub(crate) cache: Option<ChunkCache>,
}

impl<M: FileManager> Context<M> {
    
    pub fn vault(&self) -> Option<&dyn AnyVault> { panic!("STUB: not implemented") }

    pub fn cache(&self) -> Option<&ChunkCache> { panic!("STUB: not implemented") }

    pub fn with_cache(mut self, cache: ChunkCache) -> Self { panic!("STUB: not implemented") }

    pub fn with_vault<V: Vault>(self, vault: V) -> Self { panic!("STUB: not implemented") }

    pub fn with_any_vault(mut self, vault: Arc<dyn AnyVault>) -> Self { panic!("STUB: not implemented") }
}
