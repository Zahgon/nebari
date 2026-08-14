use std::{
    collections::HashMap,
    fmt::{Debug, Display},
    ops::RangeBounds,
};

use byteorder::{BigEndian, ByteOrder, ReadBytesExt, WriteBytesExt};

use super::{
    btree::BTreeEntry,
    by_id::{ByIdStats, UnversionedByIdIndex},
    modify::Modification,
    serialization::BinarySerialization,
    PagedWriter, ScanEvaluation,
};
use crate::{
    chunk_cache::CacheEntry,
    error::{Error, InternalError},
    io::File,
    roots::AbortError,
    transaction::TransactionId,
    tree::{
        btree::{Indexer, KeyOperation, ModificationContext, NodeInclusion, ScanArgs},
        by_id::ByIdIndexer,
        dynamic_order, BTreeNode, ChangeResult, ModificationResult, PageHeader, Root,
    },
    vault::AnyVault,
    ArcBytes, ChunkCache, ErrorKind,
};

pub type Unversioned = UnversionedTreeRoot<()>;

#[derive(Clone, Debug)]
pub struct UnversionedTreeRoot<Index>
where
    Index: Clone + super::EmbeddedIndex<ArcBytes<'static>> + Debug + 'static,
{
    
    pub transaction_id: Option<TransactionId>,
    
    pub by_id_root:
        BTreeEntry<UnversionedByIdIndex<Index, ArcBytes<'static>>, ByIdStats<Index::Reduced>>,

    reducer: <Self as Root>::Reducer,
}

impl<Index> Default for UnversionedTreeRoot<Index>
where
    Index: Clone + super::EmbeddedIndex<ArcBytes<'static>> + Debug + 'static,
    <Self as Root>::Reducer: Default,
{
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl<Index> UnversionedTreeRoot<Index>
where
    Index: Clone + super::EmbeddedIndex<ArcBytes<'static>> + Debug + 'static,
{
    fn modify_id_root<'a, 'w>(
        &'a mut self,
        mut modification: Modification<
            '_,
            ArcBytes<'static>,
            UnversionedByIdIndex<Index, ArcBytes<'static>>,
        >,
        writer: &'a mut PagedWriter<'w>,
        max_order: Option<usize>,
    ) -> Result<Vec<ModificationResult<UnversionedByIdIndex<Index, ArcBytes<'static>>>>, Error>
    { panic!("STUB: not implemented") }
}

impl<EmbeddedIndex> Root for UnversionedTreeRoot<EmbeddedIndex>
where
    EmbeddedIndex: Clone + super::EmbeddedIndex<ArcBytes<'static>> + 'static,
{
    const HEADER: PageHeader = PageHeader::UnversionedHeader;
    type Value = ArcBytes<'static>;
    type Index = UnversionedByIdIndex<EmbeddedIndex, Self::Value>;
    type ReducedIndex = ByIdStats<EmbeddedIndex::Reduced>;
    type Reducer = ByIdIndexer<EmbeddedIndex::Indexer>;

    fn default_with(reducer: Self::Reducer) -> Self { panic!("STUB: not implemented") }

    fn reducer(&self) -> &Self::Reducer { panic!("STUB: not implemented") }

    fn count(&self) -> u64 { panic!("STUB: not implemented") }

    fn dirty(&self) -> bool { panic!("STUB: not implemented") }

    fn initialized(&self) -> bool { panic!("STUB: not implemented") }

    fn initialize_default(&mut self) { panic!("STUB: not implemented") }

    fn serialize(
        &mut self,
        paged_writer: &mut PagedWriter<'_>,
        output: &mut Vec<u8>,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn deserialize(mut bytes: ArcBytes<'_>, reducer: Self::Reducer) -> Result<Self, Error> { panic!("STUB: not implemented") }

    fn transaction_id(&self) -> TransactionId { panic!("STUB: not implemented") }

    fn modify(
        &mut self,
        modification: Modification<'_, ArcBytes<'static>, Self::Index>,
        writer: &mut PagedWriter<'_>,
        max_order: Option<usize>,
    ) -> Result<Vec<ModificationResult<Self::Index>>, Error> { panic!("STUB: not implemented") }

    fn get_multiple<'keys, KeyEvaluator, KeyReader, Keys>(
        &self,
        keys: &mut Keys,
        key_evaluator: &mut KeyEvaluator,
        key_reader: &mut KeyReader,
        file: &mut dyn File,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
    ) -> Result<(), Error>
    where
        KeyEvaluator: FnMut(&ArcBytes<'static>, &Self::Index) -> ScanEvaluation,
        KeyReader: FnMut(ArcBytes<'static>, ArcBytes<'static>, Self::Index) -> Result<(), Error>,
        Keys: Iterator<Item = &'keys [u8]>,
    { panic!("STUB: not implemented") }

    fn scan<
        'keys,
        CallerError: Display + Debug,
        NodeEvaluator,
        KeyRangeBounds,
        KeyEvaluator,
        DataCallback,
    >(
        &self,
        range: &'keys KeyRangeBounds,
        mut args: ScanArgs<
            Self::Value,
            Self::Index,
            Self::ReducedIndex,
            CallerError,
            NodeEvaluator,
            KeyEvaluator,
            DataCallback,
        >,
        file: &mut dyn File,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
    ) -> Result<bool, AbortError<CallerError>>
    where
        NodeEvaluator: FnMut(&ArcBytes<'static>, &Self::ReducedIndex, usize) -> ScanEvaluation,
        KeyEvaluator: FnMut(&ArcBytes<'static>, &Self::Index) -> ScanEvaluation,
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
        DataCallback: FnMut(
            ArcBytes<'static>,
            &Self::Index,
            ArcBytes<'static>,
        ) -> Result<(), AbortError<CallerError>>,
    { panic!("STUB: not implemented") }

    fn copy_data_to(
        &mut self,
        include_nodes: bool,
        file: &mut dyn File,
        copied_chunks: &mut HashMap<u64, u64>,
        writer: &mut PagedWriter<'_>,
        vault: Option<&dyn AnyVault>,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }
}
