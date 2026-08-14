use std::marker::PhantomData;

use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};

use super::{btree::Reducer, BinarySerialization, PagedWriter};
use crate::{
    error::Error,
    tree::{by_sequence::SequenceId, key_entry::PositionIndex},
    ArcBytes,
};

#[derive(Clone, Debug)]
pub struct VersionedByIdIndex<EmbeddedIndex: super::EmbeddedIndex<Value>, Value> {
    
    pub sequence_id: SequenceId,
    
    pub value_length: u32,
    
    pub position: u64,
    
    pub embedded: EmbeddedIndex,

    _value: PhantomData<Value>,
}

impl<EmbeddedIndex, Value> VersionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
{
    
    pub fn new(
        sequence_id: SequenceId,
        value_length: u32,
        position: u64,
        embedded: EmbeddedIndex,
    ) -> Self { panic!("STUB: not implemented") }
}

impl<EmbeddedIndex, Value> BinarySerialization for VersionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
    Value: Send + Sync,
{
    fn serialize_to(
        &mut self,
        writer: &mut Vec<u8>,
        _paged_writer: &mut PagedWriter<'_>,
    ) -> Result<usize, Error> { panic!("STUB: not implemented") }

    fn deserialize_from(
        reader: &mut ArcBytes<'_>,
        _current_order: Option<usize>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }
}

impl<EmbeddedIndex, Value> PositionIndex for VersionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
{
    fn position(&self) -> u64 { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub struct UnversionedByIdIndex<EmbeddedIndex: super::EmbeddedIndex<Value>, Value> {
    
    pub value_length: u32,
    
    pub position: u64,
    
    pub embedded: EmbeddedIndex,

    _value: PhantomData<Value>,
}

impl<EmbeddedIndex, Value> UnversionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
{
    
    pub fn new(value_length: u32, position: u64, embedded: EmbeddedIndex) -> Self { panic!("STUB: not implemented") }
}

impl<EmbeddedIndex, Value> BinarySerialization for UnversionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
    Value: Send + Sync,
{
    fn serialize_to(
        &mut self,
        writer: &mut Vec<u8>,
        _paged_writer: &mut PagedWriter<'_>,
    ) -> Result<usize, Error> { panic!("STUB: not implemented") }

    fn deserialize_from(
        reader: &mut ArcBytes<'_>,
        _current_order: Option<usize>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }
}

impl<EmbeddedIndex, Value> PositionIndex for UnversionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
{
    fn position(&self) -> u64 { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub struct ByIdStats<EmbeddedStats> {
    
    pub alive_keys: u64,
    
    pub deleted_keys: u64,
    
    pub total_indexed_bytes: u64,
    
    pub embedded: EmbeddedStats,
}

impl<EmbeddedStats> ByIdStats<EmbeddedStats> {
    
    #[must_use]
    pub const fn total_keys(&self) -> u64 {
        self.alive_keys + self.deleted_keys
    }
}

impl<EmbeddedStats> BinarySerialization for ByIdStats<EmbeddedStats>
where
    EmbeddedStats: super::Serializable,
{
    fn serialize_to(
        &mut self,
        writer: &mut Vec<u8>,
        _paged_writer: &mut PagedWriter<'_>,
    ) -> Result<usize, Error> { panic!("STUB: not implemented") }

    fn deserialize_from(
        reader: &mut ArcBytes<'_>,
        _current_order: Option<usize>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }
}

#[derive(Clone, Default, Debug)]
pub struct ByIdIndexer<EmbeddedIndexer>(pub EmbeddedIndexer);

impl<EmbeddedIndexer, EmbeddedIndex, EmbeddedStats, Value>
    Reducer<VersionedByIdIndex<EmbeddedIndex, Value>, ByIdStats<EmbeddedStats>>
    for ByIdIndexer<EmbeddedIndexer>
where
    EmbeddedIndexer: Reducer<EmbeddedIndex, EmbeddedStats>,
    EmbeddedIndex: super::EmbeddedIndex<Value, Indexer = EmbeddedIndexer, Reduced = EmbeddedStats>,
    Value: Send + Sync + 'static,
{
    fn reduce<'a, Indexes, IndexesIter>(&self, indexes: Indexes) -> ByIdStats<EmbeddedStats>
    where
        EmbeddedIndex: 'a,
        Indexes: IntoIterator<
                Item = &'a VersionedByIdIndex<EmbeddedIndex, Value>,
                IntoIter = IndexesIter,
            > + ExactSizeIterator,
        IndexesIter: Iterator<Item = &'a VersionedByIdIndex<EmbeddedIndex, Value>>
            + ExactSizeIterator
            + Clone,
    { panic!("STUB: not implemented") }

    fn rereduce<
        'a,
        ReducedIndexes: IntoIterator<Item = &'a ByIdStats<EmbeddedStats>, IntoIter = ReducedIndexesIter>
            + ExactSizeIterator,
        ReducedIndexesIter: Iterator<Item = &'a ByIdStats<EmbeddedStats>> + ExactSizeIterator + Clone,
    >(
        &self,
        values: ReducedIndexes,
    ) -> ByIdStats<EmbeddedStats>
    where
        Self: 'a,
        EmbeddedStats: 'a,
    { panic!("STUB: not implemented") }
}

impl<EmbeddedIndexer, EmbeddedIndex, EmbeddedStats, Value>
    Reducer<UnversionedByIdIndex<EmbeddedIndex, Value>, ByIdStats<EmbeddedStats>>
    for ByIdIndexer<EmbeddedIndexer>
where
    EmbeddedIndexer: Reducer<EmbeddedIndex, EmbeddedStats>,
    EmbeddedIndex: super::EmbeddedIndex<Value, Indexer = EmbeddedIndexer, Reduced = EmbeddedStats>,
    Value: 'static,
{
    fn reduce<'a, Indexes, IndexesIter>(&self, indexes: Indexes) -> ByIdStats<EmbeddedStats>
    where
        EmbeddedIndex: 'a,
        Indexes: IntoIterator<
                Item = &'a UnversionedByIdIndex<EmbeddedIndex, Value>,
                IntoIter = IndexesIter,
            > + ExactSizeIterator,
        IndexesIter: Iterator<Item = &'a UnversionedByIdIndex<EmbeddedIndex, Value>>
            + ExactSizeIterator
            + Clone,
    { panic!("STUB: not implemented") }

    fn rereduce<'a, ReducedIndexes, ReducedIndexesIter>(
        &self,
        values: ReducedIndexes,
    ) -> ByIdStats<EmbeddedStats>
    where
        Self: 'a,
        EmbeddedStats: 'a,
        ReducedIndexes: IntoIterator<Item = &'a ByIdStats<EmbeddedStats>, IntoIter = ReducedIndexesIter>
            + ExactSizeIterator,
        ReducedIndexesIter:
            Iterator<Item = &'a ByIdStats<EmbeddedStats>> + ExactSizeIterator + Clone,
    { panic!("STUB: not implemented") }
}

impl<EmbeddedIndexer> ByIdIndexer<EmbeddedIndexer> {
    fn reduce<'a, EmbeddedIndex, EmbeddedStats, Id, Indexes, IndexesIter, Value>(
        &self,
        values: Indexes,
    ) -> ByIdStats<EmbeddedStats>
    where
        Id: IdIndex<EmbeddedIndex> + 'a,
        EmbeddedIndex:
            super::EmbeddedIndex<Value, Indexer = EmbeddedIndexer, Reduced = EmbeddedStats> + 'a,
        Indexes: IntoIterator<Item = &'a Id, IntoIter = IndexesIter> + ExactSizeIterator,
        IndexesIter: Iterator<Item = &'a Id> + ExactSizeIterator + Clone,
        EmbeddedIndexer: Reducer<EmbeddedIndex, EmbeddedStats>,
    { panic!("STUB: not implemented") }

    fn rereduce<'a, ReducedIndexes, ReducedIndexesIter, EmbeddedStats, EmbeddedIndex>(
        &self,
        values: ReducedIndexes,
    ) -> ByIdStats<EmbeddedStats>
    where
        EmbeddedStats: 'a,
        ReducedIndexes: IntoIterator<Item = &'a ByIdStats<EmbeddedStats>, IntoIter = ReducedIndexesIter>
            + ExactSizeIterator,
        ReducedIndexesIter:
            Iterator<Item = &'a ByIdStats<EmbeddedStats>> + ExactSizeIterator + Clone,
        EmbeddedIndexer: Reducer<EmbeddedIndex, EmbeddedStats>,
    { panic!("STUB: not implemented") }
}

pub trait IdIndex<EmbeddedIndex> {
    fn value_size(&self) -> u32;
    fn position(&self) -> u64;
    fn embedded(&self) -> &EmbeddedIndex;
}

impl<EmbeddedIndex, Value> IdIndex<EmbeddedIndex> for UnversionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
{
    fn value_size(&self) -> u32 { panic!("STUB: not implemented") }

    fn position(&self) -> u64 { panic!("STUB: not implemented") }

    fn embedded(&self) -> &EmbeddedIndex { panic!("STUB: not implemented") }
}

impl<EmbeddedIndex, Value> IdIndex<EmbeddedIndex> for VersionedByIdIndex<EmbeddedIndex, Value>
where
    EmbeddedIndex: super::EmbeddedIndex<Value>,
{
    fn value_size(&self) -> u32 { panic!("STUB: not implemented") }

    fn position(&self) -> u64 { panic!("STUB: not implemented") }

    fn embedded(&self) -> &EmbeddedIndex { panic!("STUB: not implemented") }
}
