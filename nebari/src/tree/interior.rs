use std::{
    collections::HashMap,
    fmt::{Debug, Display},
};

use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};

use super::{btree::BTreeEntry, read_chunk, BinarySerialization, PagedWriter};
use crate::{
    chunk_cache::CacheEntry,
    error::Error,
    io::File,
    tree::{btree::NodeInclusion, key_entry::PositionIndex},
    vault::AnyVault,
    AbortError, ArcBytes, ChunkCache, ErrorKind,
};

#[derive(Clone, Debug)]
pub struct Interior<Index, ReducedIndex> {
    
    pub key: ArcBytes<'static>,
    
    pub position: Pointer<Index, ReducedIndex>,
    
    pub stats: ReducedIndex,
}

#[derive(Clone, Debug)]
pub enum Pointer<Index, ReducedIndex> {
    
    OnDisk(u64),
    
    Loaded {
        
        previous_location: Option<u64>,
        
        entry: Box<BTreeEntry<Index, ReducedIndex>>,
    },
}

impl<
        Index: BinarySerialization + Debug + Clone + 'static,
        ReducedIndex: BinarySerialization + Debug + Clone + 'static,
    > Pointer<Index, ReducedIndex>
{
    
    #[allow(clippy::missing_panics_doc)] 
    pub fn load(
        &mut self,
        file: &mut dyn File,
        validate_crc: bool,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
        current_order: Option<usize>,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    pub fn get(&mut self) -> Option<&BTreeEntry<Index, ReducedIndex>> { panic!("STUB: not implemented") }

    pub fn get_mut(&mut self) -> Option<&mut BTreeEntry<Index, ReducedIndex>> { panic!("STUB: not implemented") }

    #[must_use]
    pub fn position(&self) -> Option<u64> { panic!("STUB: not implemented") }

    #[allow(clippy::missing_panics_doc)]
    pub fn map_loaded_entry<
        Output,
        CallerError: Display + Debug,
        Cb: FnOnce(
            &BTreeEntry<Index, ReducedIndex>,
            &mut dyn File,
        ) -> Result<Output, AbortError<CallerError>>,
    >(
        &self,
        file: &mut dyn File,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
        current_order: Option<usize>,
        callback: Cb,
    ) -> Result<Output, AbortError<CallerError>> { panic!("STUB: not implemented") }
}

impl<
        Index: Clone + PositionIndex + BinarySerialization + Debug + 'static,
        ReducedIndex: Clone + BinarySerialization + Debug + 'static,
    > Interior<Index, ReducedIndex>
{
    
    pub fn new<Reducer: super::Reducer<Index, ReducedIndex>>(
        entry: BTreeEntry<Index, ReducedIndex>,
        reducer: &Reducer,
    ) -> Self { panic!("STUB: not implemented") }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn copy_data_to<Callback>(
        &mut self,
        include_nodes: NodeInclusion,
        file: &mut dyn File,
        copied_chunks: &mut HashMap<u64, u64>,
        writer: &mut PagedWriter<'_>,
        vault: Option<&dyn AnyVault>,
        scratch: &mut Vec<u8>,
        index_callback: &mut Callback,
    ) -> Result<bool, Error>
    where
        Callback: FnMut(
            &ArcBytes<'static>,
            &mut Index,
            &mut dyn File,
            &mut HashMap<u64, u64>,
            &mut PagedWriter<'_>,
            Option<&dyn AnyVault>,
        ) -> Result<bool, Error>,
    { panic!("STUB: not implemented") }
}

impl<
        Index: Clone + BinarySerialization + Debug + 'static,
        ReducedIndex: Clone + BinarySerialization + Debug + 'static,
    > BinarySerialization for Interior<Index, ReducedIndex>
{
    fn serialize_to(
        &mut self,
        writer: &mut Vec<u8>,
        paged_writer: &mut PagedWriter<'_>,
    ) -> Result<usize, Error> { panic!("STUB: not implemented") }

    fn deserialize_from(
        reader: &mut ArcBytes<'_>,
        current_order: Option<usize>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }
}
