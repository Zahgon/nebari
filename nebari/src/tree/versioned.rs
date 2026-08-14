use std::{
    array::TryFromSliceError,
    collections::HashMap,
    fmt::{Debug, Display},
    ops::RangeBounds,
};

use byteorder::{BigEndian, ByteOrder, ReadBytesExt, WriteBytesExt};

use super::{
    btree::BTreeEntry,
    by_id::{ByIdStats, VersionedByIdIndex},
    by_sequence::{BySequenceIndex, BySequenceStats},
    modify::Modification,
    serialization::BinarySerialization,
    ChangeResult, PagedWriter, ScanEvaluation, PAGE_SIZE,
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
        by_sequence::{BySequenceReducer, SequenceId},
        dynamic_order,
        key_entry::KeyEntry,
        modify::Operation,
        BTreeNode, Interior, ModificationResult, PageHeader, PersistenceMode, Reducer, Root,
    },
    vault::AnyVault,
    ArcBytes, ChunkCache, ErrorKind,
};

pub type Versioned = VersionedTreeRoot<()>;

#[derive(Clone, Debug)]
pub struct VersionedTreeRoot<EmbeddedIndex>
where
    EmbeddedIndex: super::EmbeddedIndex<ArcBytes<'static>>,
{
    
    pub transaction_id: TransactionId,
    
    pub sequence: SequenceId,
    
    pub by_sequence_root: BTreeEntry<BySequenceIndex<EmbeddedIndex>, BySequenceStats>,
    
    pub by_id_root: BTreeEntry<
        VersionedByIdIndex<EmbeddedIndex, ArcBytes<'static>>,
        ByIdStats<EmbeddedIndex::Reduced>,
    >,

    reducer: ByIdIndexer<EmbeddedIndex::Indexer>,
}
impl<EmbeddedIndex> Default for VersionedTreeRoot<EmbeddedIndex>
where
    EmbeddedIndex: super::EmbeddedIndex<ArcBytes<'static>> + Clone + Debug + 'static,
    EmbeddedIndex::Indexer: Default,
{
    fn default() -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub enum Children<Index, ReducedIndex> {
    Leaves(Vec<KeyEntry<Index>>),
    Interiors(Vec<Interior<Index, ReducedIndex>>),
}

impl<EmbeddedIndex> VersionedTreeRoot<EmbeddedIndex>
where
    EmbeddedIndex: super::EmbeddedIndex<ArcBytes<'static>> + Clone + Debug + 'static,
    ByIdIndexer<EmbeddedIndex::Indexer>: Reducer<
        VersionedByIdIndex<EmbeddedIndex, ArcBytes<'static>>,
        ByIdStats<EmbeddedIndex::Reduced>,
    >,
{
    fn modify_sequence_root(
        &mut self,
        mut modification: Modification<
            '_,
            BySequenceIndex<EmbeddedIndex>,
            BySequenceIndex<EmbeddedIndex>,
        >,
        writer: &mut PagedWriter<'_>,
        max_order: Option<usize>,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn modify_id_root(
        &mut self,
        mut modification: Modification<
            '_,
            ArcBytes<'static>,
            VersionedByIdIndex<EmbeddedIndex, ArcBytes<'static>>,
        >,
        changes: &mut EntryChanges<EmbeddedIndex>,
        writer: &mut PagedWriter<'_>,
        max_order: Option<usize>,
    ) -> Result<Vec<ModificationResult<VersionedByIdIndex<EmbeddedIndex, ArcBytes<'static>>>>, Error>
    { panic!("STUB: not implemented") }
}

impl<EmbeddedIndex> Root for VersionedTreeRoot<EmbeddedIndex>
where
    EmbeddedIndex: super::EmbeddedIndex<ArcBytes<'static>> + Clone + Debug + 'static,
{
    const HEADER: PageHeader = PageHeader::VersionedHeader;
    type Value = ArcBytes<'static>;
    type Index = VersionedByIdIndex<EmbeddedIndex, Self::Value>;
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
        ScanDataCallback,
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
            ScanDataCallback,
        >,
        file: &mut dyn File,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
    ) -> Result<bool, AbortError<CallerError>>
    where
        NodeEvaluator: FnMut(&ArcBytes<'static>, &Self::ReducedIndex, usize) -> ScanEvaluation,
        KeyEvaluator: FnMut(&ArcBytes<'static>, &Self::Index) -> ScanEvaluation,
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
        ScanDataCallback: FnMut(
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

pub struct EntryChanges<Embedded> {
    pub current_sequence: SequenceId,
    pub changes: Vec<EntryChange<Embedded>>,
}

impl<Embedded> Default for EntryChanges<Embedded> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

pub struct EntryChange<Embedded> {
    pub key_sequence: KeySequence<Embedded>,
    pub value_position: u64,
    pub value_size: u32,
}

#[derive(Debug)]
pub struct KeySequence<Embedded> {
    
    pub key: ArcBytes<'static>,
    
    pub sequence: SequenceId,
    
    pub last_sequence: Option<SequenceId>,
    
    pub embedded: Option<Embedded>,
}

impl<'a> TryFrom<&'a [u8]> for SequenceId {
    type Error = TryFromSliceError;

    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct SequenceEntry<Embedded> {
    
    pub index: BySequenceIndex<Embedded>,
    
    pub value: Option<ArcBytes<'static>>,
}

#[derive(Debug)]
pub struct SequenceIndex<Embedded> {
    
    pub sequence: SequenceId,
    
    pub index: BySequenceIndex<Embedded>,
}
