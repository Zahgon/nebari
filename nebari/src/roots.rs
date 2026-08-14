use std::{
    any::Any,
    borrow::{Borrow, Cow},
    collections::HashMap,
    convert::Infallible,
    fmt::{Debug, Display},
    fs,
    ops::{Deref, DerefMut, RangeBounds},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU16, Ordering},
        Arc,
    },
};

use flume::Sender;
use once_cell::sync::Lazy;
use parking_lot::{MappedMutexGuard, Mutex, MutexGuard};

use crate::{
    context::Context,
    error::Error,
    io::{fs::StdFileManager, FileManager, ManagedFile, PathId},
    transaction::{LogEntry, ManagedTransaction, TransactionId, TransactionManager},
    tree::{
        self,
        root::{AnyReducer, AnyTreeRoot},
        state::AnyTreeState,
        EmbeddedIndex, KeySequence, Modification, ModificationResult, Operation, PersistenceMode,
        ScanEvaluation, SequenceEntry, SequenceId, SequenceIndex, State, TransactableCompaction,
        TreeEntry, TreeFile, TreeRoot, TreeValueIndex, VersionedTreeRoot,
    },
    vault::AnyVault,
    ArcBytes, ChunkCache, ErrorKind,
};

#[derive(Debug)]
pub struct Roots<File: ManagedFile> {
    data: Arc<Data<File>>,
}

#[derive(Debug)]
struct Data<File: ManagedFile> {
    context: Context<File::Manager>,
    transactions: TransactionManager<File::Manager>,
    thread_pool: ThreadPool<File>,
    path: PathBuf,
    tree_states: Mutex<HashMap<String, Box<dyn AnyTreeState>>>,
    tree_paths: Mutex<HashMap<String, PathId>>,
}

impl<File: ManagedFile> Roots<File> {
    fn open<P: Into<PathBuf> + Send>(
        path: P,
        context: Context<File::Manager>,
        thread_pool: ThreadPool<File>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    #[must_use]
    pub fn path(&self) -> &Path { panic!("STUB: not implemented") }

    pub fn context(&self) -> &Context<File::Manager> { panic!("STUB: not implemented") }

    #[must_use]
    pub fn transactions(&self) -> &TransactionManager<File::Manager> { panic!("STUB: not implemented") }

    pub fn tree<Root: tree::Root>(
        &self,
        root: TreeRoot<Root, File>,
    ) -> Result<Tree<Root, File>, Error> { panic!("STUB: not implemented") }

    fn tree_path(&self, name: &str) -> PathId { panic!("STUB: not implemented") }

    pub fn delete_tree(&self, name: impl Into<Cow<'static, str>>) -> Result<bool, Error> { panic!("STUB: not implemented") }

    pub fn tree_names(&self) -> Result<Vec<String>, Error> { panic!("STUB: not implemented") }

    fn tree_state<Root: tree::Root>(&self, root: TreeRoot<Root, File>) -> State<Root> { panic!("STUB: not implemented") }

    fn tree_states<R: Borrow<T>, T: AnyTreeRoot<File> + ?Sized>(
        &self,
        trees: &[R],
    ) -> Vec<Box<dyn AnyTreeState>> { panic!("STUB: not implemented") }

    pub fn transaction<R: Borrow<T>, T: AnyTreeRoot<File> + ?Sized>(
        &self,
        trees: &[R],
    ) -> Result<ExecutingTransaction<File>, Error> { panic!("STUB: not implemented") }
}

fn check_name(name: &str) -> Result<(), Error> { panic!("STUB: not implemented") }

impl<File: ManagedFile> Clone for Roots<File> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

#[must_use]
pub struct ExecutingTransaction<File: ManagedFile> {
    roots: Roots<File>,
    trees: Vec<UnlockedTransactionTree<File>>,
    transaction: Option<ManagedTransaction<File::Manager>>,
}

#[must_use]
pub struct UnlockedTransactionTree<File: ManagedFile>(Mutex<Box<dyn AnyTransactionTree<File>>>);

impl<File: ManagedFile> UnlockedTransactionTree<File> {
    fn new(file: Box<dyn AnyTransactionTree<File>>) -> Self { panic!("STUB: not implemented") }

    pub fn lock<Root: tree::Root>(&self) -> LockedTransactionTree<'_, Root, File> { panic!("STUB: not implemented") }
}

#[must_use]
pub struct LockedTransactionTree<'transaction, Root: tree::Root, File: ManagedFile>(
    MappedMutexGuard<'transaction, TransactionTree<Root, File>>,
);

impl<'transaction, Root: tree::Root, File: ManagedFile> Deref
    for LockedTransactionTree<'transaction, Root, File>
{
    type Target = TransactionTree<Root, File>;

    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

impl<'transaction, Root: tree::Root, File: ManagedFile> DerefMut
    for LockedTransactionTree<'transaction, Root, File>
{
    fn deref_mut(&mut self) -> &mut Self::Target { panic!("STUB: not implemented") }
}

impl<File: ManagedFile> ExecutingTransaction<File> {
    
    #[must_use]
    #[allow(clippy::missing_panics_doc)]
    pub fn entry(&self) -> &LogEntry<'static> { panic!("STUB: not implemented") }

    #[must_use]
    #[allow(clippy::missing_panics_doc)]
    pub fn entry_mut(&mut self) -> &mut LogEntry<'static> { panic!("STUB: not implemented") }

    #[allow(clippy::missing_panics_doc)]
    pub fn commit(mut self) -> Result<(), Error> { panic!("STUB: not implemented") }

    pub fn rollback(self) { panic!("STUB: not implemented") }

    pub fn tree<Root: tree::Root>(
        &self,
        index: usize,
    ) -> Option<LockedTransactionTree<'_, Root, File>> { panic!("STUB: not implemented") }

    pub fn unlocked_tree(&self, index: usize) -> Option<&UnlockedTransactionTree<File>> { panic!("STUB: not implemented") }

    fn rollback_tree_states(&mut self) { panic!("STUB: not implemented") }
}

impl<File: ManagedFile> Drop for ExecutingTransaction<File> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

pub struct TransactionTree<Root: tree::Root, File: ManagedFile> {
    pub(crate) transaction_id: TransactionId,
    
    pub tree: TreeFile<Root, File>,
}

pub trait AnyTransactionTree<File: ManagedFile>: Any + Send + Sync {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn state(&self) -> Box<dyn AnyTreeState>;

    fn commit(&mut self) -> Result<(), Error>;
    fn rollback(&self);
}

impl<Root: tree::Root, File: ManagedFile> AnyTransactionTree<File> for TransactionTree<Root, File> {
    fn as_any(&self) -> &dyn Any { panic!("STUB: not implemented") }
    fn as_any_mut(&mut self) -> &mut dyn Any { panic!("STUB: not implemented") }

    fn state(&self) -> Box<dyn AnyTreeState> { panic!("STUB: not implemented") }

    fn commit(&mut self) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn rollback(&self) { panic!("STUB: not implemented") }
}

impl<File: ManagedFile, Index> TransactionTree<VersionedTreeRoot<Index>, File>
where
    Index: Clone + EmbeddedIndex<ArcBytes<'static>> + Debug + 'static,
{
    
    #[must_use]
    pub fn current_sequence_id(&self) -> SequenceId { panic!("STUB: not implemented") }

    pub fn scan_sequences<CallerError, Range, KeyEvaluator, DataCallback>(
        &mut self,
        range: Range,
        forwards: bool,
        key_evaluator: &mut KeyEvaluator,
        data_callback: &mut DataCallback,
    ) -> Result<(), AbortError<CallerError>>
    where
        Range: RangeBounds<SequenceId> + Debug + 'static,
        KeyEvaluator: FnMut(KeySequence<Index>) -> ScanEvaluation,
        DataCallback:
            FnMut(KeySequence<Index>, ArcBytes<'static>) -> Result<(), AbortError<CallerError>>,
        CallerError: Display + Debug,
    { panic!("STUB: not implemented") }

    pub fn get_multiple_by_sequence<Sequences>(
        &mut self,
        sequences: Sequences,
    ) -> Result<HashMap<SequenceId, (ArcBytes<'static>, Option<ArcBytes<'static>>)>, Error>
    where
        Sequences: Iterator<Item = SequenceId>,
    { panic!("STUB: not implemented") }

    pub fn get_multiple_indexes_by_sequence<Sequences>(
        &mut self,
        sequences: Sequences,
    ) -> Result<Vec<SequenceIndex<Index>>, Error>
    where
        Sequences: Iterator<Item = SequenceId>,
    { panic!("STUB: not implemented") }

    pub fn get_multiple_with_indexes_by_sequence<Sequences>(
        &mut self,
        sequences: Sequences,
    ) -> Result<HashMap<SequenceId, SequenceEntry<Index>>, Error>
    where
        Sequences: Iterator<Item = SequenceId>,
    { panic!("STUB: not implemented") }
}

impl<Root: tree::Root, File: ManagedFile> TransactionTree<Root, File> {
    
    pub fn set(
        &mut self,
        key: impl Into<ArcBytes<'static>>,
        value: impl Into<Root::Value>,
    ) -> Result<Root::Index, Error> { panic!("STUB: not implemented") }

    pub fn modify<'a>(
        &mut self,
        keys: Vec<ArcBytes<'a>>,
        operation: Operation<'a, Root::Value, Root::Index>,
    ) -> Result<Vec<ModificationResult<Root::Index>>, Error> { panic!("STUB: not implemented") }

    pub fn replace(
        &mut self,
        key: impl Into<ArcBytes<'static>>,
        value: impl Into<Root::Value>,
    ) -> Result<(Option<Root::Value>, Root::Index), Error> { panic!("STUB: not implemented") }

    pub fn get(&mut self, key: &[u8]) -> Result<Option<Root::Value>, Error> { panic!("STUB: not implemented") }

    pub fn get_index(&mut self, key: &[u8]) -> Result<Option<Root::Index>, Error> { panic!("STUB: not implemented") }

    pub fn get_with_index(&mut self, key: &[u8]) -> Result<Option<TreeValueIndex<Root>>, Error> { panic!("STUB: not implemented") }

    pub fn remove(&mut self, key: &[u8]) -> Result<Option<TreeValueIndex<Root>>, Error> { panic!("STUB: not implemented") }

    pub fn compare_and_swap<Old>(
        &mut self,
        key: &[u8],
        old: Option<&Old>,
        new: Option<Root::Value>,
    ) -> Result<(), CompareAndSwapError<Root::Value>>
    where
        Old: PartialEq,
        Root::Value: AsRef<Old> + Clone,
    { panic!("STUB: not implemented") }

    pub fn get_multiple<'keys, KeysIntoIter, KeysIter>(
        &mut self,
        keys: KeysIntoIter,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Value)>, Error>
    where
        KeysIntoIter: IntoIterator<Item = &'keys [u8], IntoIter = KeysIter>,
        KeysIter: Iterator<Item = &'keys [u8]> + ExactSizeIterator,
    { panic!("STUB: not implemented") }

    pub fn get_multiple_indexes<'keys, KeysIntoIter, KeysIter>(
        &mut self,
        keys: KeysIntoIter,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Index)>, Error>
    where
        KeysIntoIter: IntoIterator<Item = &'keys [u8], IntoIter = KeysIter>,
        KeysIter: Iterator<Item = &'keys [u8]> + ExactSizeIterator,
    { panic!("STUB: not implemented") }

    pub fn get_multiple_with_indexes<'keys, KeysIntoIter, KeysIter>(
        &mut self,
        keys: KeysIntoIter,
    ) -> Result<Vec<TreeEntry<Root>>, Error>
    where
        KeysIntoIter: IntoIterator<Item = &'keys [u8], IntoIter = KeysIter>,
        KeysIter: Iterator<Item = &'keys [u8]> + ExactSizeIterator,
    { panic!("STUB: not implemented") }

    pub fn get_range<'keys, KeyRangeBounds>(
        &mut self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Value)>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
    { panic!("STUB: not implemented") }

    pub fn get_range_indexes<'keys, KeyRangeBounds>(
        &mut self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Index)>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
    { panic!("STUB: not implemented") }

    pub fn get_range_with_indexes<'keys, KeyRangeBounds>(
        &mut self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Vec<TreeEntry<Root>>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
    { panic!("STUB: not implemented") }

    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(skip(self, node_evaluator, key_evaluator, callback))
    )]
    pub fn scan<'b, 'keys, CallerError, KeyRangeBounds, NodeEvaluator, KeyEvaluator, DataCallback>(
        &mut self,
        range: &'keys KeyRangeBounds,
        forwards: bool,
        mut node_evaluator: NodeEvaluator,
        mut key_evaluator: KeyEvaluator,
        mut callback: DataCallback,
    ) -> Result<(), AbortError<CallerError>>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
        NodeEvaluator: FnMut(&ArcBytes<'static>, &Root::ReducedIndex, usize) -> ScanEvaluation,
        KeyEvaluator: FnMut(&ArcBytes<'static>, &Root::Index) -> ScanEvaluation,
        DataCallback: FnMut(
            ArcBytes<'static>,
            &Root::Index,
            Root::Value,
        ) -> Result<(), AbortError<CallerError>>,
        CallerError: Display + Debug,
    { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn reduce<'keys, KeyRangeBounds>(
        &mut self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Option<Root::ReducedIndex>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + Clone + ?Sized,
    { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn first_key(&mut self) -> Result<Option<ArcBytes<'static>>, Error> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn first(&mut self) -> Result<Option<(ArcBytes<'static>, Root::Value)>, Error> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn last_key(&mut self) -> Result<Option<ArcBytes<'static>>, Error> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn last(&mut self) -> Result<Option<(ArcBytes<'static>, Root::Value)>, Error> { panic!("STUB: not implemented") }
}

#[derive(Debug, thiserror::Error)]
pub enum CompareAndSwapError<Value: Debug> {
    
    #[error("value did not match. existing value: {0:?}")]
    Conflict(Option<Value>),
    
    #[error("error during compare_and_swap: {0}")]
    Error(#[from] Error),
}

#[derive(Debug)]
#[must_use]
pub struct Config<M: FileManager = StdFileManager> {
    path: PathBuf,
    vault: Option<Arc<dyn AnyVault>>,
    cache: Option<ChunkCache>,
    file_manager: Option<M>,
    thread_pool: Option<ThreadPool<M::File>>,
}

impl<M: FileManager> Clone for Config<M> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl Config<StdFileManager> {
    
    pub fn new<P: AsRef<Path>>(path: P) -> Self { panic!("STUB: not implemented") }

    pub fn default_for<P: AsRef<Path>>(path: P) -> Self { panic!("STUB: not implemented") }

    pub fn file_manager<M: FileManager>(self, file_manager: M) -> Config<M> { panic!("STUB: not implemented") }
}

impl<M: FileManager> Config<M> {
    
    pub fn vault<V: AnyVault>(mut self, vault: V) -> Self { panic!("STUB: not implemented") }

    pub fn cache(mut self, cache: ChunkCache) -> Self { panic!("STUB: not implemented") }

    pub fn shared_thread_pool(mut self, thread_pool: &ThreadPool<M::File>) -> Self { panic!("STUB: not implemented") }

    pub fn open(self) -> Result<Roots<M::File>, Error> { panic!("STUB: not implemented") }
}

pub struct Tree<Root: tree::Root, File: ManagedFile> {
    roots: Roots<File>,
    path: PathId,
    state: State<Root>,
    reducer: Arc<dyn AnyReducer>,
    vault: Option<Arc<dyn AnyVault>>,
    name: Cow<'static, str>,
}

impl<Root: tree::Root, File: ManagedFile> Clone for Tree<Root, File> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<Root: tree::Root, File: ManagedFile> Tree<Root, File> {
    
    #[must_use]
    pub fn name(&self) -> &str { panic!("STUB: not implemented") }

    #[must_use]
    pub fn path(&self) -> &Path { panic!("STUB: not implemented") }

    #[must_use]
    pub fn count(&self) -> u64 { panic!("STUB: not implemented") }

    #[allow(clippy::missing_panics_doc)]
    pub fn set(
        &self,
        key: impl Into<ArcBytes<'static>>,
        value: impl Into<Root::Value>,
    ) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn begin_transaction(&self) -> Result<ExecutingTransaction<File>, Error> { panic!("STUB: not implemented") }

    pub fn open_for_read(&self) -> Result<TreeFile<Root, File>, Error> { panic!("STUB: not implemented") }

    pub fn open_for_write(&self) -> Result<TreeFile<Root, File>, Error> { panic!("STUB: not implemented") }

    pub fn get(&self, key: &[u8]) -> Result<Option<Root::Value>, Error> { panic!("STUB: not implemented") }

    pub fn get_index(&self, key: &[u8]) -> Result<Option<Root::Index>, Error> { panic!("STUB: not implemented") }

    pub fn get_with_index(&self, key: &[u8]) -> Result<Option<TreeValueIndex<Root>>, Error> { panic!("STUB: not implemented") }

    #[allow(clippy::missing_panics_doc)]
    pub fn replace(
        &self,
        key: impl Into<ArcBytes<'static>>,
        value: impl Into<Root::Value>,
    ) -> Result<(Option<Root::Value>, Root::Index), Error> { panic!("STUB: not implemented") }

    #[allow(clippy::missing_panics_doc)]
    pub fn modify<'a>(
        &self,
        keys: Vec<ArcBytes<'a>>,
        operation: Operation<'a, Root::Value, Root::Index>,
    ) -> Result<Vec<ModificationResult<Root::Index>>, Error> { panic!("STUB: not implemented") }

    #[allow(clippy::missing_panics_doc)]
    pub fn remove(&self, key: &[u8]) -> Result<Option<TreeValueIndex<Root>>, Error> { panic!("STUB: not implemented") }

    #[allow(clippy::missing_panics_doc)]
    pub fn compare_and_swap<Old>(
        &self,
        key: &[u8],
        old: Option<&Old>,
        new: Option<Root::Value>,
    ) -> Result<(), CompareAndSwapError<Root::Value>>
    where
        Old: PartialEq,
        Root::Value: AsRef<Old> + Clone,
    { panic!("STUB: not implemented") }

    #[allow(clippy::needless_pass_by_value)]
    pub fn get_multiple<'keys, Keys>(
        &self,
        keys: Keys,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Value)>, Error>
    where
        Keys: Iterator<Item = &'keys [u8]> + ExactSizeIterator + Clone,
    { panic!("STUB: not implemented") }

    #[allow(clippy::needless_pass_by_value)]
    pub fn get_multiple_indexes<'keys, KeysIntoIter, KeysIter>(
        &self,
        keys: KeysIntoIter,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Index)>, Error>
    where
        KeysIntoIter: IntoIterator<Item = &'keys [u8], IntoIter = KeysIter> + Clone,
        KeysIter: Iterator<Item = &'keys [u8]> + ExactSizeIterator,
    { panic!("STUB: not implemented") }

    #[allow(clippy::needless_pass_by_value)]
    pub fn get_multiple_with_indexes<'keys, KeysIntoIter, KeysIter>(
        &self,
        keys: KeysIntoIter,
    ) -> Result<Vec<TreeEntry<Root>>, Error>
    where
        KeysIntoIter: IntoIterator<Item = &'keys [u8], IntoIter = KeysIter> + Clone,
        KeysIter: Iterator<Item = &'keys [u8]> + ExactSizeIterator,
    { panic!("STUB: not implemented") }

    pub fn get_range<'keys, KeyRangeBounds>(
        &self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Value)>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + Clone + ?Sized,
    { panic!("STUB: not implemented") }

    pub fn get_range_indexes<'keys, KeyRangeBounds>(
        &self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Vec<(ArcBytes<'static>, Root::Index)>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
    { panic!("STUB: not implemented") }

    pub fn get_range_with_indexes<'keys, KeyRangeBounds>(
        &self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Vec<TreeEntry<Root>>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + ?Sized,
    { panic!("STUB: not implemented") }

    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(skip(self, node_evaluator, key_evaluator, callback))
    )]
    pub fn scan<'keys, CallerError, KeyRangeBounds, NodeEvaluator, KeyEvaluator, DataCallback>(
        &self,
        range: &'keys KeyRangeBounds,
        forwards: bool,
        mut node_evaluator: NodeEvaluator,
        mut key_evaluator: KeyEvaluator,
        mut callback: DataCallback,
    ) -> Result<(), AbortError<CallerError>>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + Clone + ?Sized,
        NodeEvaluator: FnMut(&ArcBytes<'static>, &Root::ReducedIndex, usize) -> ScanEvaluation,
        KeyEvaluator: FnMut(&ArcBytes<'static>, &Root::Index) -> ScanEvaluation,
        DataCallback: FnMut(
            ArcBytes<'static>,
            &Root::Index,
            Root::Value,
        ) -> Result<(), AbortError<CallerError>>,
        CallerError: Display + Debug,
    { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn reduce<'keys, KeyRangeBounds>(
        &self,
        range: &'keys KeyRangeBounds,
    ) -> Result<Option<Root::ReducedIndex>, Error>
    where
        KeyRangeBounds: RangeBounds<&'keys [u8]> + Debug + Clone + ?Sized,
    { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn first_key(&self) -> Result<Option<ArcBytes<'static>>, Error> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn first(&self) -> Result<Option<(ArcBytes<'static>, Root::Value)>, Error> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn last_key(&self) -> Result<Option<ArcBytes<'static>>, Error> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    pub fn last(&self) -> Result<Option<(ArcBytes<'static>, Root::Value)>, Error> { panic!("STUB: not implemented") }

    pub fn compact(&self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl<Root: tree::Root, File: ManagedFile> AnyTreeRoot<File> for Tree<Root, File> {
    fn name(&self) -> &str { panic!("STUB: not implemented") }

    fn default_state(&self) -> Box<dyn AnyTreeState> { panic!("STUB: not implemented") }

    fn begin_transaction(
        &self,
        transaction_id: TransactionId,
        file_path: &PathId,
        state: &dyn AnyTreeState,
        context: &Context<File::Manager>,
        transactions: Option<&TransactionManager<File::Manager>>,
    ) -> Result<Box<dyn AnyTransactionTree<File>>, Error> { panic!("STUB: not implemented") }
}

impl<File: ManagedFile, Index> Tree<VersionedTreeRoot<Index>, File>
where
    Index: EmbeddedIndex<ArcBytes<'static>> + Clone + Debug + 'static,
{
    
    #[must_use]
    pub fn current_sequence_id(&self) -> SequenceId { panic!("STUB: not implemented") }

    pub fn scan_sequences<CallerError, Range, KeyEvaluator, DataCallback>(
        &self,
        range: Range,
        forwards: bool,
        mut key_evaluator: KeyEvaluator,
        mut data_callback: DataCallback,
    ) -> Result<(), AbortError<CallerError>>
    where
        Range: Clone + RangeBounds<SequenceId> + Debug + 'static,
        KeyEvaluator: FnMut(KeySequence<Index>) -> ScanEvaluation,
        DataCallback:
            FnMut(KeySequence<Index>, ArcBytes<'static>) -> Result<(), AbortError<CallerError>>,
        CallerError: Display + Debug,
    { panic!("STUB: not implemented") }

    #[allow(clippy::needless_pass_by_value)]
    pub fn get_multiple_by_sequence<Sequences>(
        &self,
        sequences: Sequences,
    ) -> Result<HashMap<SequenceId, (ArcBytes<'static>, Option<ArcBytes<'static>>)>, Error>
    where
        Sequences: Iterator<Item = SequenceId> + Clone,
    { panic!("STUB: not implemented") }

    #[allow(clippy::needless_pass_by_value)]
    pub fn get_multiple_indexes_by_sequence<Sequences>(
        &self,
        sequences: Sequences,
    ) -> Result<Vec<SequenceIndex<Index>>, Error>
    where
        Sequences: Iterator<Item = SequenceId> + Clone,
    { panic!("STUB: not implemented") }

    #[allow(clippy::needless_pass_by_value)]
    pub fn get_multiple_with_indexes_by_sequence<Sequences>(
        &self,
        sequences: Sequences,
    ) -> Result<HashMap<SequenceId, SequenceEntry<Index>>, Error>
    where
        Sequences: Iterator<Item = SequenceId> + Clone,
    { panic!("STUB: not implemented") }
}

#[derive(thiserror::Error, Debug)]
pub enum AbortError<CallerError: Display + Debug = Infallible> {
    
    #[error("other error: {0}")]
    Other(CallerError),
    
    #[error("database error: {0}")]
    Nebari(#[from] Error),
}

impl AbortError<Infallible> {
    
    #[must_use]
    pub fn infallible(self) -> Error { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct ThreadPool<File>
where
    File: ManagedFile,
{
    sender: flume::Sender<ThreadCommit<File>>,
    receiver: flume::Receiver<ThreadCommit<File>>,
    thread_count: Arc<AtomicU16>,
    maximum_threads: usize,
}

impl<File: ManagedFile> ThreadPool<File> {
    
    #[must_use]
    pub fn new(maximum_threads: usize) -> Self { panic!("STUB: not implemented") }

    fn commit_trees(
        &self,
        trees: Vec<UnlockedTransactionTree<File>>,
    ) -> Result<Vec<Box<dyn AnyTransactionTree<File>>>, Error> { panic!("STUB: not implemented") }
}

impl<File: ManagedFile> Clone for ThreadPool<File> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<File: ManagedFile> Default for ThreadPool<File> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

#[allow(clippy::needless_pass_by_value)]
fn transaction_commit_thread<File: ManagedFile>(receiver: flume::Receiver<ThreadCommit<File>>) { panic!("STUB: not implemented") }

struct ThreadCommit<File>
where
    File: ManagedFile,
{
    tree: Box<dyn AnyTransactionTree<File>>,
    completion_sender: Sender<Result<Box<dyn AnyTransactionTree<File>>, Error>>,
}

fn catch_compaction_and_retry<R, F: Fn() -> Result<R, Error>>(func: F) -> Result<R, Error> { panic!("STUB: not implemented") }

fn catch_compaction_and_retry_abortable<
    R,
    E: Display + Debug,
    F: FnMut() -> Result<R, AbortError<E>>,
>(
    mut func: F,
) -> Result<R, AbortError<E>> { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use byteorder::{BigEndian, ByteOrder};
    use tempfile::tempdir;

    use super::*;
    use crate::{
        io::{any::AnyFileManager, fs::StdFileManager, memory::MemoryFileManager},
        test_util::RotatorVault,
        tree::{Root, Unversioned, ValueIndex, Versioned},
    };

    fn basic_get_set<M: FileManager>(file_manager: M) {
        let tempdir = tempdir().unwrap();
        let roots = Config::new(tempdir.path())
            .file_manager(file_manager)
            .open()
            .unwrap();

        let tree = roots.tree(Versioned::tree("test")).unwrap();
        tree.set(b"test", b"value").unwrap();
        let result = tree.get(b"test").unwrap().expect("key not found");

        assert_eq!(result, b"value");
    }

    #[test]
    fn memory_basic_get_set() {
        basic_get_set(MemoryFileManager::default());
    }

    #[test]
    fn std_basic_get_set() {
        basic_get_set(StdFileManager::default());
    }

    #[test]
    fn basic_transaction_isolation_test() {
        let tempdir = tempdir().unwrap();

        let roots = Config::<StdFileManager>::new(tempdir.path())
            .open()
            .unwrap();
        let tree = roots.tree(Versioned::tree("test")).unwrap();
        tree.set(b"test", b"value").unwrap();

        let transaction = roots.transaction(&[Versioned::tree("test")]).unwrap();

        transaction
            .tree::<Versioned>(0)
            .unwrap()
            .set(b"test", b"updated value")
            .unwrap();

        let result = transaction
            .tree::<Versioned>(0)
            .unwrap()
            .get(b"test")
            .unwrap()
            .expect("key not found");
        assert_eq!(result, b"updated value");

        let result = tree.get(b"test").unwrap().expect("key not found");
        assert_eq!(result, b"value");

        transaction.commit().unwrap();

        let result = tree.get(b"test").unwrap().expect("key not found");
        assert_eq!(result, b"updated value");
    }

    #[test]
    fn basic_transaction_rollback_test() {
        let tempdir = tempdir().unwrap();

        let roots = Config::<StdFileManager>::new(tempdir.path())
            .open()
            .unwrap();
        let tree = roots.tree(Versioned::tree("test")).unwrap();
        tree.set(b"test", b"value").unwrap();

        let transaction = roots.transaction(&[Versioned::tree("test")]).unwrap();

        transaction
            .tree::<Versioned>(0)
            .unwrap()
            .set(b"test", b"updated value")
            .unwrap();

        transaction.rollback();

        let result = tree.get(b"test").unwrap().expect("key not found");
        assert_eq!(result, b"value");

        let transaction = roots.transaction(&[Versioned::tree("test")]).unwrap();
        
        let result = transaction
            .tree::<Versioned>(0)
            .unwrap()
            .get(b"test")
            .unwrap()
            .expect("key not found");
        assert_eq!(result, b"value");
    }

    #[test]
    fn std_compact_test_versioned() {
        compact_test::<Versioned, _>(StdFileManager::default());
    }

    #[test]
    fn std_compact_test_unversioned() {
        compact_test::<Unversioned, _>(StdFileManager::default());
    }

    #[test]
    fn memory_compact_test_versioned() {
        compact_test::<Versioned, _>(MemoryFileManager::default());
    }

    #[test]
    fn memory_compact_test_unversioned() {
        compact_test::<Unversioned, _>(MemoryFileManager::default());
    }

    #[test]
    fn any_compact_test_versioned() {
        compact_test::<Versioned, _>(AnyFileManager::std());
        compact_test::<Versioned, _>(AnyFileManager::memory());
    }

    #[test]
    fn any_compact_test_unversioned() {
        compact_test::<Unversioned, _>(AnyFileManager::std());
        compact_test::<Unversioned, _>(AnyFileManager::memory());
    }

    fn compact_test<R: Root<Value = ArcBytes<'static>>, M: FileManager>(file_manager: M)
    where
        R::Reducer: Default,
    {
        const OPERATION_COUNT: usize = 256;
        const WORKER_COUNT: usize = 4;
        let tempdir = tempdir().unwrap();

        let roots = Config::new(tempdir.path())
            .file_manager(file_manager)
            .open()
            .unwrap();
        let tree = roots.tree(R::tree("test")).unwrap();
        tree.set("foo", b"bar").unwrap();

        let mut threads = Vec::new();
        for worker in 0..WORKER_COUNT {
            let tree = tree.clone();
            threads.push(std::thread::spawn(move || {
                for relative_id in 0..OPERATION_COUNT {
                    let absolute_id = (worker * OPERATION_COUNT + relative_id) as u64;
                    tree.set(absolute_id.to_be_bytes(), absolute_id.to_be_bytes())
                        .unwrap();
                    let ValueIndex { value, .. } = tree
                        .remove(&absolute_id.to_be_bytes())
                        .unwrap()
                        .ok_or_else(|| panic!("value not found: {:?}", absolute_id))
                        .unwrap();
                    assert_eq!(BigEndian::read_u64(&value), absolute_id);
                    tree.set(absolute_id.to_be_bytes(), absolute_id.to_be_bytes())
                        .unwrap();
                    let newer_value = tree
                        .get(&absolute_id.to_be_bytes())
                        .unwrap()
                        .expect("couldn't find found");
                    assert_eq!(value, newer_value);
                }
            }));
        }

        threads.push(std::thread::spawn(move || {
            
            while tree.count() < (OPERATION_COUNT * WORKER_COUNT) as u64 {
                tree.compact().unwrap();
            }
        }));

        for thread in threads {
            thread.join().unwrap();
        }
    }

    #[test]
    fn name_tests() {
        assert!(check_name("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_-.").is_ok());
        assert!(check_name("=").is_err());
        assert!(check_name("_transactions").is_err());
    }

    #[test]
    fn context_encryption_tests() {
        let tempdir = tempdir().unwrap();

        {
            let roots = Config::<StdFileManager>::new(tempdir.path())
                .vault(RotatorVault::new(13))
                .open()
                .unwrap();
            let tree = roots.tree(Versioned::tree("test")).unwrap();
            tree.set(b"test", b"value").unwrap();
            let other_tree = roots
                .tree(Versioned::tree("test-otherkey").with_vault(RotatorVault::new(42)))
                .unwrap();
            other_tree.set(b"test", b"other").unwrap();
        }
        
        {
            let roots = Config::<StdFileManager>::new(tempdir.path())
                .vault(RotatorVault::new(13))
                .open()
                .unwrap();
            let tree = roots.tree(Versioned::tree("test")).unwrap();
            let value = tree.get(b"test").unwrap();
            assert_eq!(value.as_deref(), Some(&b"value"[..]));

            let bad_tree = roots.tree(Versioned::tree("test-otherkey")).unwrap();
            assert!(bad_tree.get(b"test").is_err());

            let tree = roots
                .tree(Versioned::tree("test-otherkey").with_vault(RotatorVault::new(42)))
                .unwrap();
            let value = tree.get(b"test").unwrap();
            assert_eq!(value.as_deref(), Some(&b"other"[..]));
        }
        {
            let roots = Config::<StdFileManager>::new(tempdir.path())
                .open()
                .unwrap();
            
            let bad_tree = roots.tree(Versioned::tree("test")).unwrap();
            assert!(bad_tree.get(b"test").is_err());

            let bad_tree = roots
                .tree(Versioned::tree("test").with_vault(RotatorVault::new(13)))
                .unwrap();
            assert_eq!(bad_tree.get(b"test").unwrap(), None);
        }
    }

    #[test]
    fn too_large_transaction() {
        let tempdir = tempdir().unwrap();

        let config = Config::<StdFileManager>::new(tempdir.path());
        {
            let roots = config.clone().open().unwrap();

            let mut transaction = roots.transaction(&[Versioned::tree("test")]).unwrap();

            transaction
                .tree::<Versioned>(0)
                .unwrap()
                .set(b"test", vec![0; 16 * 1024 * 1024])
                .unwrap();

            assert!(matches!(
                transaction
                    .entry_mut()
                    .set_data(vec![0; 16 * 1024 * 1024 - 7])
                    .unwrap_err()
                    .kind,
                ErrorKind::ValueTooLarge
            ));
            
            transaction.rollback();
        }
        
        {
            let roots = config.open().unwrap();

            let transaction = roots.transaction(&[Versioned::tree("test")]).unwrap();

            transaction
                .tree::<Versioned>(0)
                .unwrap()
                .set(b"test", b"updated value")
                .unwrap();

            transaction.commit().unwrap();
        }
    }
}
