use std::fmt::Display;

use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};

use crate::{
    error::Error,
    tree::{btree::Reducer, key_entry::PositionIndex, BinarySerialization, PagedWriter},
    ArcBytes, ErrorKind,
};

#[derive(Default, Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct SequenceId(pub u64);

impl From<u64> for SequenceId {
    fn from(id: u64) -> Self { panic!("STUB: not implemented") }
}

impl From<SequenceId> for u64 {
    fn from(id: SequenceId) -> Self { panic!("STUB: not implemented") }
}

impl SequenceId {
    #[must_use]
    pub(crate) const fn valid(self) -> bool {
        self.0 > 0
    }

    pub fn next_sequence(&self) -> Option<Self> { panic!("STUB: not implemented") }
}

impl Display for SequenceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub struct BySequenceIndex<Embedded> {
    
    pub key: ArcBytes<'static>,
    
    pub last_sequence: Option<SequenceId>,
    
    pub value_length: u32,
    
    pub position: u64,
    
    pub embedded: Option<Embedded>,
}

impl<Embedded> BinarySerialization for BySequenceIndex<Embedded>
where
    Embedded: super::EmbeddedIndex<ArcBytes<'static>>,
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

impl<Embedded> PositionIndex for BySequenceIndex<Embedded> {
    fn position(&self) -> u64 { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub struct BySequenceStats {
    
    pub total_sequences: u64,
}

impl BinarySerialization for BySequenceStats {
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
pub struct BySequenceReducer;

impl<Embedded> Reducer<BySequenceIndex<Embedded>, BySequenceStats> for BySequenceReducer {
    fn reduce<'a, Indexes, IndexesIter>(&self, indexes: Indexes) -> BySequenceStats
    where
        BySequenceIndex<Embedded>: 'a,
        Indexes: IntoIterator<Item = &'a BySequenceIndex<Embedded>, IntoIter = IndexesIter>
            + ExactSizeIterator,
        IndexesIter: Iterator<Item = &'a BySequenceIndex<Embedded>> + ExactSizeIterator + Clone,
    { panic!("STUB: not implemented") }

    fn rereduce<'a, ReducedIndexes, ReducedIndexesIter>(
        &self,
        values: ReducedIndexes,
    ) -> BySequenceStats
    where
        Self: 'a,
        ReducedIndexes: IntoIterator<Item = &'a BySequenceStats, IntoIter = ReducedIndexesIter>
            + ExactSizeIterator,
        ReducedIndexesIter: Iterator<Item = &'a BySequenceStats> + ExactSizeIterator,
    { panic!("STUB: not implemented") }
}
