use std::{
    collections::HashMap,
    convert::Infallible,
    fmt::{Debug, Display},
    marker::PhantomData,
    ops::{Bound, RangeBounds},
};

use byteorder::{ReadBytesExt, WriteBytesExt};

use super::{
    interior::Interior,
    key_entry::KeyEntry,
    modify::{Modification, Operation},
    serialization::BinarySerialization,
    ChangeResult, KeyRange, PagedWriter,
};
use crate::{
    chunk_cache::CacheEntry,
    error::Error,
    io::File,
    tree::{key_entry::PositionIndex, read_chunk, versioned::Children, ScanEvaluation},
    vault::AnyVault,
    AbortError, ArcBytes, ChunkCache, ErrorKind,
};

#[derive(Clone, Debug)]
pub struct BTreeEntry<Index, ReducedIndex> {
    
    pub dirty: bool,
    
    pub node: BTreeNode<Index, ReducedIndex>,
}

#[derive(Clone, Debug)]
pub enum BTreeNode<Index, ReducedIndex> {
    
    Uninitialized,
    
    Leaf(Vec<KeyEntry<Index>>),
    
    Interior(Vec<Interior<Index, ReducedIndex>>),
}

impl<Index, ReducedIndex> From<BTreeNode<Index, ReducedIndex>> for BTreeEntry<Index, ReducedIndex> {
    fn from(node: BTreeNode<Index, ReducedIndex>) -> Self { panic!("STUB: not implemented") }
}

impl<Index, ReducedIndex> Default for BTreeEntry<Index, ReducedIndex> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

pub trait Reducer<Index, ReducedIndex = Index>: Debug + Clone + Send + Sync {
    
    fn reduce<'a, Indexes, IndexesIter>(&self, indexes: Indexes) -> ReducedIndex
    where
        Index: 'a,
        Indexes: IntoIterator<Item = &'a Index, IntoIter = IndexesIter> + ExactSizeIterator,
        IndexesIter: Iterator<Item = &'a Index> + ExactSizeIterator + Clone;

    fn rereduce<'a, ReducedIndexes, ReducedIndexesIter>(
        &self,
        values: ReducedIndexes,
    ) -> ReducedIndex
    where
        Self: 'a,
        ReducedIndex: 'a,
        ReducedIndexes: IntoIterator<Item = &'a ReducedIndex, IntoIter = ReducedIndexesIter>
            + ExactSizeIterator,
        ReducedIndexesIter: Iterator<Item = &'a ReducedIndex> + ExactSizeIterator + Clone;
}

pub trait Indexer<Value, Index>: Debug + Send + Sync {
    
    fn index(&self, key: &ArcBytes<'_>, value: Option<&Value>) -> Index;
}

impl<Index> Reducer<Index, ()> for () {
    fn reduce<'a, Indexes, IndexesIter>(&self, _indexes: Indexes) -> Self
    where
        Index: 'a,
        Indexes: IntoIterator<Item = &'a Index, IntoIter = IndexesIter> + ExactSizeIterator,
        IndexesIter: Iterator<Item = &'a Index> + ExactSizeIterator + Clone,
    { panic!("STUB: not implemented") }

    fn rereduce<'a, ReducedIndexes, ReducedIndexesIter>(&self, _values: ReducedIndexes) -> Self
    where
        Self: 'a,
        ReducedIndexes:
            IntoIterator<Item = &'a (), IntoIter = ReducedIndexesIter> + ExactSizeIterator,
        ReducedIndexesIter: Iterator<Item = &'a ()> + ExactSizeIterator + Clone,
    { panic!("STUB: not implemented") }
}

pub struct ModificationContext<Value, Index, ReducedIndex, Indexer, Loader, IndexReducer>
where
    Indexer: FnMut(
        &ArcBytes<'_>,
        Option<&Value>,
        Option<&Index>,
        &mut PagedWriter<'_>,
    ) -> Result<KeyOperation<Index>, Error>,
    IndexReducer: Reducer<Index, ReducedIndex>,
    Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<Value>, Error>,
{
    
    pub current_order: usize,
    
    pub minimum_children: usize,
    
    pub indexer: Indexer,
    
    pub loader: Loader,
    
    pub reducer: IndexReducer,
    _phantom: PhantomData<(Value, Index, ReducedIndex)>,
}

impl<Value, Index, ReducedIndex, Indexer, Loader, IndexReducer>
    ModificationContext<Value, Index, ReducedIndex, Indexer, Loader, IndexReducer>
where
    Indexer: FnMut(
        &ArcBytes<'_>,
        Option<&Value>,
        Option<&Index>,
        &mut PagedWriter<'_>,
    ) -> Result<KeyOperation<Index>, Error>,
    IndexReducer: Reducer<Index, ReducedIndex>,
    Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<Value>, Error>,
{
    
    pub fn new(
        current_order: usize,
        minimum_children: usize,
        indexer: Indexer,
        loader: Loader,
        reducer: IndexReducer,
    ) -> Self { panic!("STUB: not implemented") }
}

#[cfg(any(debug_assertions, feature = "paranoid"))]
macro_rules! assert_children_order {
    ($children:expr) => {
        assert_eq!(
            $children
                .windows(2)
                .find_map(|w| (w[0].key > w[1].key).then(|| (&w[0].key, &w[1].key))),
            None
        );
    };
}
#[cfg(not(any(debug_assertions, feature = "paranoid")))]
macro_rules! assert_children_order {
    ($children:expr) => {};
}

impl<Index, ReducedIndex> BTreeEntry<Index, ReducedIndex>
where
    Index: PositionIndex + Clone + BinarySerialization + Debug + 'static,
    ReducedIndex: Clone + BinarySerialization + Debug + 'static,
{
    
    pub fn modify<IndexedType, Indexer, Loader, IndexReducer>(
        &mut self,
        modification: &mut Modification<'_, IndexedType, Index>,
        context: &mut ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        max_key: Option<&ArcBytes<'_>>,
        writer: &mut PagedWriter<'_>,
    ) -> Result<ChangeResult, Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn clean_up_leaf(
        children: &mut [KeyEntry<Index>],
        current_order: usize,
        minimum_children: usize,
    ) -> ChangeResult { panic!("STUB: not implemented") }

    fn clean_up_interior(
        children: &mut [Interior<Index, ReducedIndex>],
        current_order: usize,
        minimum_children: usize,
    ) -> ChangeResult { panic!("STUB: not implemented") }

    #[allow(clippy::too_many_lines)] 
    fn modify_leaf<IndexedType, Indexer, Loader, IndexReducer>(
        children: &mut Vec<KeyEntry<Index>>,
        modification: &mut Modification<'_, IndexedType, Index>,
        context: &mut ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        max_key: Option<&ArcBytes<'_>>,
        writer: &mut PagedWriter<'_>,
    ) -> Result<bool, Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn modify_interior<IndexedType, Indexer, Loader, IndexReducer>(
        children: &mut Vec<Interior<Index, ReducedIndex>>,
        modification: &mut Modification<'_, IndexedType, Index>,
        context: &mut ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        max_key: Option<&ArcBytes<'_>>,
        writer: &mut PagedWriter<'_>,
    ) -> Result<ChangeResult, Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn process_interior_change_result<IndexedType, Indexer, Loader, IndexReducer>(
        result: ChangeResult,
        child_index: usize,
        children: &mut Vec<Interior<Index, ReducedIndex>>,
        context: &ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        writer: &mut PagedWriter<'_>,
    ) -> Result<(ChangeResult, bool), Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn process_absorb<IndexedType, Indexer, Loader, IndexReducer>(
        child_index: usize,
        children: &mut Vec<Interior<Index, ReducedIndex>>,
        context: &ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        writer: &mut PagedWriter<'_>,
    ) -> Result<(ChangeResult, bool), Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn process_interior_split<IndexedType, Indexer, Loader, IndexReducer>(
        child_index: usize,
        children: &mut Vec<Interior<Index, ReducedIndex>>,
        context: &ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        writer: &mut PagedWriter<'_>,
    ) -> Result<(ChangeResult, bool), Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn steal_children_from_start<IndexedType, Indexer, Loader, IndexReducer>(
        child_index: usize,
        children: &mut [Interior<Index, ReducedIndex>],
        context: &ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        writer: &mut PagedWriter<'_>,
    ) -> Result<(ChangeResult, bool), Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn steal_children_from_end<IndexedType, Indexer, Loader, IndexReducer>(
        child_index: usize,
        children: &mut [Interior<Index, ReducedIndex>],
        context: &ModificationContext<
            IndexedType,
            Index,
            ReducedIndex,
            Indexer,
            Loader,
            IndexReducer,
        >,
        writer: &mut PagedWriter<'_>,
    ) -> Result<ChangeResult, Error>
    where
        Indexer: FnMut(
            &ArcBytes<'_>,
            Option<&IndexedType>,
            Option<&Index>,
            &mut PagedWriter<'_>,
        ) -> Result<KeyOperation<Index>, Error>,
        IndexReducer: Reducer<Index, ReducedIndex>,
        Loader: FnMut(&Index, &mut PagedWriter<'_>) -> Result<Option<IndexedType>, Error>,
    { panic!("STUB: not implemented") }

    fn count(&self) -> usize { panic!("STUB: not implemented") }

    fn absorb(
        &mut self,
        children: Children<Index, ReducedIndex>,
        insert_at_top: bool,
        current_order: usize,
        minimum_children: usize,
        writer: &mut PagedWriter<'_>,
    ) -> Result<ChangeResult, Error> { panic!("STUB: not implemented") }

    pub(crate) fn split<R>(
        &mut self,
        reducer: &R,
    ) -> (Interior<Index, ReducedIndex>, Interior<Index, ReducedIndex>)
    where
        R: Reducer<Index, ReducedIndex>,
    { panic!("STUB: not implemented") }

    pub fn split_root<R>(&mut self, reducer: &R)
    where
        R: Reducer<Index, ReducedIndex>,
    { panic!("STUB: not implemented") }

    #[must_use]
    pub fn stats<R: Reducer<Index, ReducedIndex>>(&self, reducer: &R) -> ReducedIndex { panic!("STUB: not implemented") }

    #[must_use]
    #[allow(clippy::missing_panics_doc)]
    pub fn max_key(&self) -> &ArcBytes<'static> { panic!("STUB: not implemented") }

    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(skip(self, args, file, vault, cache))
    )]
    pub fn scan<
        'k,
        'keys,
        CallerError: Display + Debug,
        KeyRangeBounds,
        NodeEvaluator,
        KeyEvaluator,
        ScanDataCallback,
    >(
        &self,
        range: &'keys KeyRangeBounds,
        args: &mut ScanArgs<
            ArcBytes<'static>,
            Index,
            ReducedIndex,
            CallerError,
            NodeEvaluator,
            KeyEvaluator,
            ScanDataCallback,
        >,
        file: &mut dyn File,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
        current_depth: usize,
    ) -> Result<bool, AbortError<CallerError>>
    where
        NodeEvaluator: FnMut(&ArcBytes<'static>, &ReducedIndex, usize) -> ScanEvaluation,
        KeyEvaluator: FnMut(&ArcBytes<'static>, &Index) -> ScanEvaluation,
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
        ScanDataCallback: FnMut(
            ArcBytes<'static>,
            &Index,
            ArcBytes<'static>,
        ) -> Result<(), AbortError<CallerError>>,
    { panic!("STUB: not implemented") }

    pub fn get_multiple<KeyEvaluator, KeyReader, Keys, Bytes>(
        &self,
        keys: &mut Keys,
        mut key_evaluator: KeyEvaluator,
        mut key_reader: KeyReader,
        file: &mut dyn File,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
    ) -> Result<(), Error>
    where
        KeyEvaluator: for<'k> FnMut(&'k ArcBytes<'static>, &'k Index) -> ScanEvaluation,
        KeyReader: FnMut(ArcBytes<'static>, ArcBytes<'static>, Index) -> Result<(), Error>,
        Keys: Iterator<Item = Bytes>,
        Bytes: AsRef<[u8]>,
    { panic!("STUB: not implemented") }

    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(skip(self, key_evaluator, keys, key_reader, file, vault, cache))
    )]
    fn get<KeyEvaluator, KeyReader, Keys, Bytes>(
        &self,
        keys: &mut KeyRange<Keys, Bytes>,
        key_evaluator: &mut KeyEvaluator,
        key_reader: &mut KeyReader,
        file: &mut dyn File,
        vault: Option<&dyn AnyVault>,
        cache: Option<&ChunkCache>,
    ) -> Result<bool, Error>
    where
        KeyEvaluator: FnMut(&ArcBytes<'static>, &Index) -> ScanEvaluation,
        KeyReader: FnMut(ArcBytes<'static>, &Index) -> Result<(), AbortError<Infallible>>,
        Keys: Iterator<Item = Bytes>,
        Bytes: AsRef<[u8]>,
    { panic!("STUB: not implemented") }

    #[allow(clippy::too_many_arguments)]
    pub fn copy_data_to<Callback>(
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

#[derive(Clone, Debug, Copy, Eq, PartialEq)]
pub enum NodeInclusion {
    
    Exclude,
    
    IncludeNext,
    
    Include,
}

impl NodeInclusion {
    pub(crate) const fn next(self) -> Self {
        match self {
            Self::Exclude => Self::Exclude,
            Self::IncludeNext | Self::Include => Self::Include,
        }
    }

    pub(crate) const fn should_include(self) -> bool {
        matches!(self, Self::Include)
    }
}

impl<
        Index: Clone + BinarySerialization + Debug + 'static,
        ReducedIndex: Clone + BinarySerialization + Debug + 'static,
    > BinarySerialization for BTreeEntry<Index, ReducedIndex>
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

#[derive(Debug)]
pub enum KeyOperation<T> {
    
    Skip,
    
    Set(T),
    
    Remove,
}

struct DirectionalSliceIterator<'a, I> {
    forwards: bool,
    index: usize,
    contents: &'a [I],
}

impl<'a, I> DirectionalSliceIterator<'a, I> {
    pub const fn new(forwards: bool, contents: &'a [I]) -> Self {
        Self {
            forwards,
            contents,
            index: if forwards { 0 } else { contents.len() },
        }
    }
}

impl<'a, I> Iterator for DirectionalSliceIterator<'a, I> {
    type Item = &'a I;

    fn next(&mut self) -> Option<Self::Item> { panic!("STUB: not implemented") }
}

pub struct ScanArgs<
    Value,
    Index,
    ReducedIndex,
    CallerError: Display + Debug,
    NodeEvaluator,
    KeyEvaluator,
    DataCallback,
> where
    NodeEvaluator: FnMut(&ArcBytes<'static>, &ReducedIndex, usize) -> ScanEvaluation,
    KeyEvaluator: FnMut(&ArcBytes<'static>, &Index) -> ScanEvaluation,
    DataCallback: FnMut(ArcBytes<'static>, &Index, Value) -> Result<(), AbortError<CallerError>>,
{
    
    pub forwards: bool,
    
    pub node_evaluator: NodeEvaluator,
    
    pub key_evaluator: KeyEvaluator,
    
    pub data_callback: DataCallback,
    _phantom: PhantomData<(Value, Index, ReducedIndex, CallerError)>,
}

impl<
        Value,
        Index,
        ReducedIndex,
        CallerError: Display + Debug,
        NodeEvaluator,
        KeyEvaluator,
        DataCallback,
    > ScanArgs<Value, Index, ReducedIndex, CallerError, NodeEvaluator, KeyEvaluator, DataCallback>
where
    NodeEvaluator: FnMut(&ArcBytes<'static>, &ReducedIndex, usize) -> ScanEvaluation,
    KeyEvaluator: FnMut(&ArcBytes<'static>, &Index) -> ScanEvaluation,
    DataCallback: FnMut(ArcBytes<'static>, &Index, Value) -> Result<(), AbortError<CallerError>>,
{
    
    pub fn new(
        forwards: bool,
        node_evaluator: NodeEvaluator,
        key_evaluator: KeyEvaluator,
        data_callback: DataCallback,
    ) -> Self { panic!("STUB: not implemented") }
}
