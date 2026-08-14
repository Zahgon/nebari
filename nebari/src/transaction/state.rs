use std::{
    borrow::Cow,
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use lru::LruCache;
use parking_lot::{Mutex, MutexGuard};

use super::{LogEntry, TransactionHandle, TreeLock, TreeLocks};
use crate::transaction::TransactionId;

const UNINITIALIZED_ID: u64 = 0;

#[derive(Clone, Debug)]
pub struct State {
    state: Arc<ActiveState>,
}

#[derive(Debug)]
struct ActiveState {
    path: PathBuf,
    current_transaction_id: AtomicU64,
    tree_locks: Mutex<HashMap<Cow<'static, [u8]>, TreeLock>>,
    log_position: Mutex<LogPosition>,
    known_completed_transactions: Mutex<LruCache<TransactionId, Option<u64>>>,
}

#[derive(Debug)]
pub struct LogPosition {
    
    pub file_offset: u64,
    
    pub last_written_transaction: TransactionId,
}

impl Default for LogPosition {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl State {
    
    pub fn from_path(path: impl AsRef<Path>) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn initialize(&self, last_written_transaction: TransactionId, log_position: u64) { panic!("STUB: not implemented") }

    #[must_use]
    pub fn current_transaction_id(&self) -> Option<TransactionId> { panic!("STUB: not implemented") }

    #[must_use]
    pub fn next_transaction_id(&self) -> TransactionId { panic!("STUB: not implemented") }

    #[must_use]
    pub fn path(&self) -> &Path { panic!("STUB: not implemented") }

    #[must_use]
    pub fn len(&self) -> u64 { panic!("STUB: not implemented") }

    #[must_use]
    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    fn fetch_tree_locks<'a>(&self, trees: impl Iterator<Item = &'a [u8]>, locks: &mut TreeLocks) { panic!("STUB: not implemented") }

    #[must_use]
    pub fn new_transaction<
        'a,
        I: IntoIterator<Item = &'a [u8], IntoIter = II>,
        II: ExactSizeIterator<Item = &'a [u8]>,
    >(
        &self,
        trees: I,
    ) -> TransactionHandle { panic!("STUB: not implemented") }

    pub(crate) fn note_transaction_id_status(
        &self,
        transaction_id: TransactionId,
        position: Option<u64>,
    ) { panic!("STUB: not implemented") }

    pub(crate) fn note_transaction_ids_completed(
        &self,
        transaction_ids: &[(TransactionId, Option<u64>)],
    ) { panic!("STUB: not implemented") }

    #[allow(clippy::option_option)]
    pub(crate) fn transaction_id_position(
        &self,
        transaction_id: TransactionId,
    ) -> Option<Option<u64>> { panic!("STUB: not implemented") }
}

impl State {
    pub(crate) fn lock_for_write(&self) -> MutexGuard<'_, LogPosition> { panic!("STUB: not implemented") }
}
