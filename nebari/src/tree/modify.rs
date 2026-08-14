use std::{
    fmt::Debug,
    ops::{Deref, DerefMut},
};

use super::btree::KeyOperation;
use crate::{error::Error, transaction::TransactionId, ArcBytes, ErrorKind};

#[derive(Debug)]
pub struct Modification<'a, T, Index> {
    
    pub persistence_mode: PersistenceMode,
    
    pub keys: Vec<ArcBytes<'a>>,
    
    pub operation: Operation<'a, T, Index>,
}

impl<'a, T, Index> Modification<'a, T, Index> {
    
    pub fn prepare(&mut self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum PersistenceMode {
    
    Transactional(TransactionId),
    
    Sync,
    
    Flush,
}

impl PersistenceMode {
    
    #[must_use]
    pub const fn transaction_id(&self) -> Option<TransactionId> {
        if let Self::Transactional(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    #[must_use]
    pub const fn should_synchronize(&self) -> bool {
        matches!(self, Self::Transactional(_) | Self::Sync)
    }
}

impl From<TransactionId> for PersistenceMode {
    fn from(id: TransactionId) -> Self { panic!("STUB: not implemented") }
}

impl From<Option<TransactionId>> for PersistenceMode {
    fn from(maybe_transactional: Option<TransactionId>) -> Self { panic!("STUB: not implemented") }
}

pub enum Operation<'a, T, Index> {
    
    Set(T),
    
    SetEach(Vec<T>),
    
    Remove,
    
    CompareSwap(CompareSwap<'a, T, Index>),
}

impl<'a, T: Debug, Index> Debug for Operation<'a, T, Index> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

pub type CompareSwapFn<'a, T, Index> =
    dyn FnMut(&ArcBytes<'a>, Option<&Index>, Option<T>) -> KeyOperation<T> + 'a;

pub struct CompareSwap<'a, T, Index>(&'a mut CompareSwapFn<'a, T, Index>);

impl<'a, T, Index> CompareSwap<'a, T, Index> {
    
    pub fn new<F: FnMut(&ArcBytes<'_>, Option<&Index>, Option<T>) -> KeyOperation<T> + 'a>(
        callback: &'a mut F,
    ) -> Self { panic!("STUB: not implemented") }
}

impl<'a, T, Index> Debug for CompareSwap<'a, T, Index> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl<'a, T, Index> Deref for CompareSwap<'a, T, Index> {
    type Target = CompareSwapFn<'a, T, Index>;

    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

impl<'a, T, Index> DerefMut for CompareSwap<'a, T, Index> {
    fn deref_mut(&mut self) -> &mut Self::Target { panic!("STUB: not implemented") }
}
