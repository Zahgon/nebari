use std::{
    any::Any,
    borrow::Cow,
    collections::HashMap,
    fmt::{Debug, Display},
    marker::PhantomData,
    ops::RangeBounds,
    sync::Arc,
};

use crate::{
    error::Error,
    io::{File, ManagedFile, PathId},
    roots::AnyTransactionTree,
    transaction::{TransactionId, TransactionManager},
    tree::{
        btree::ScanArgs, state::AnyTreeState, Modification, ModificationResult, PageHeader,
        PagedWriter, Reducer, ScanEvaluation, State, TreeFile,
    },
    vault::AnyVault,
    AbortError, ArcBytes, ChunkCache, Context, TransactionTree, Vault,
};

pub trait Root: Debug + Send + Sync + Clone + 'static {
    
    const HEADER: PageHeader;

    type Index: Clone + Debug + 'static;
    
    type ReducedIndex: Clone + Debug + 'static;
    
    type Reducer: Reducer<Self::Index, Self::ReducedIndex> + 'static;
    
    type Value: Debug + 'static;

    fn default_with(reducer: Self::Reducer) -> Self;

    fn reducer(&self) -> &Self::Reducer;

    fn count(&self) -> u64;

    fn tree<File: ManagedFile>(name: impl Into<Cow<'static, str>>) -> TreeRoot<Self, File>
    where
        Self::Reducer: Default,
    { panic!("STUB: not implemented") }

    fn tree_with_reducer<File: ManagedFile>(
        name: impl Into<Cow<'static, str>>,
        reducer: Self::Reducer,
    ) -> TreeRoot<Self, File> { panic!("STUB: not implemented") }

    fn dirty(&self) -> bool;

    fn initialized(&self) -> bool;

    fn initialize_default(&mut self);

    fn serialize(
        &mut self,
        paged_writer: &mut PagedWriter<'_>,
        output: &mut Vec<u8>,
    ) -> Result<(), Error>;

    fn deserialize(bytes: ArcBytes<'_>, reducer: Self::Reducer) -> Result<Self, Error>;

    fn transaction_id(&self) -> TransactionId;

    fn modify<'a, 'w>(
        &'a mut self,
        modification: Modification<'_, Self::Value, Self::Index>,
        writer: &'a mut PagedWriter<'w>,
        max_order: Option<usize>,
    ) -> Result<Vec<ModificationResult<Self::Index>>, Error>;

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
        KeyReader: FnMut(ArcBytes<'static>, Self::Value, Self::Index) -> Result<(), Error>,
        Keys: Iterator<Item = &'keys [u8]>;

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
        args: ScanArgs<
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
            Self::Value,
        ) -> Result<(), AbortError<CallerError>>;

    fn copy_data_to(
        &mut self,
        include_nodes: bool,
        file: &mut dyn File,
        copied_chunks: &mut HashMap<u64, u64>,
        writer: &mut PagedWriter<'_>,
        vault: Option<&dyn AnyVault>,
    ) -> Result<(), Error>;
}

#[must_use]
pub struct TreeRoot<R: Root, File: ManagedFile> {
    
    pub name: Cow<'static, str>,
    
    pub vault: Option<Arc<dyn AnyVault>>,
    
    pub(crate) reducer: Arc<dyn AnyReducer>,
    _phantom: PhantomData<(R, File)>,
}

pub trait AnyReducer: Send + Sync + 'static {
    fn as_any(&self) -> &dyn Any;
}

impl<T> AnyReducer for T
where
    T: Any + Send + Sync + 'static,
{
    fn as_any(&self) -> &dyn Any { panic!("STUB: not implemented") }
}

impl<R: Root, File: ManagedFile> TreeRoot<R, File> {
    
    pub fn with_vault<V: Vault>(mut self, vault: V) -> Self { panic!("STUB: not implemented") }
}

impl<R: Root, File: ManagedFile> Clone for TreeRoot<R, File> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

pub trait AnyTreeRoot<File: ManagedFile> {
    
    fn name(&self) -> &str;
    
    fn default_state(&self) -> Box<dyn AnyTreeState>;
    
    fn begin_transaction(
        &self,
        transaction_id: TransactionId,
        file_path: &PathId,
        state: &dyn AnyTreeState,
        context: &Context<File::Manager>,
        transactions: Option<&TransactionManager<File::Manager>>,
    ) -> Result<Box<dyn AnyTransactionTree<File>>, Error>;
}

impl<R: Root, File: ManagedFile> AnyTreeRoot<File> for TreeRoot<R, File> {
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
