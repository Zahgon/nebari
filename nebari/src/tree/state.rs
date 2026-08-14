use std::{fmt::Debug, sync::Arc};

use parking_lot::{Mutex, MutexGuard, RwLock};

use crate::chunk_cache::AnySendSync;

#[derive(Clone, Debug)]
#[must_use]
pub struct State<Root: super::Root> {
    reader: Arc<RwLock<Arc<ActiveState<Root>>>>,
    writer: Arc<Mutex<ActiveState<Root>>>,
}

impl<Root> State<Root>
where
    Root: super::Root,
{
    
    pub fn new(file_id: Option<u64>, max_order: Option<usize>, root: Root) -> Self { panic!("STUB: not implemented") }
    
    pub fn initialized(file_id: Option<u64>, max_order: Option<usize>, mut root: Root) -> Self { panic!("STUB: not implemented") }

    pub fn lock(&self) -> MutexGuard<'_, ActiveState<Root>> { panic!("STUB: not implemented") }

    #[must_use]
    pub fn read(&self) -> Arc<ActiveState<Root>> { panic!("STUB: not implemented") }
}

impl<Root> Default for State<Root>
where
    Root: super::Root + Default,
{
    fn default() -> Self { panic!("STUB: not implemented") }
}

pub trait AnyTreeState: AnySendSync + Debug {
    fn cloned(&self) -> Box<dyn AnyTreeState>;
    fn publish(&self);
}

impl<Root: super::Root> AnyTreeState for State<Root> {
    fn cloned(&self) -> Box<dyn AnyTreeState> { panic!("STUB: not implemented") }

    fn publish(&self) { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, Default)]
pub struct ActiveState<Root: super::Root> {
    
    pub file_id: Option<u64>,
    
    pub current_position: u64,
    
    pub root: Root,
    
    pub max_order: Option<usize>,
}

impl<Root> ActiveState<Root>
where
    Root: super::Root,
{
    
    pub fn initialized(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn publish(&self, state: &State<Root>) { panic!("STUB: not implemented") }

    pub(crate) fn rollback(&mut self, state: &State<Root>) { panic!("STUB: not implemented") }
}
