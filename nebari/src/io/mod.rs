
use std::{
    borrow::Borrow,
    collections::HashSet,
    fmt::Debug,
    hash::Hash,
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use parking_lot::{RwLock, RwLockUpgradableReadGuard, RwLockWriteGuard};

use crate::error::Error;

pub mod any;

pub mod fs;

pub mod memory;

pub trait ManagedFile: File {
    
    type Manager: FileManager<File = Self>;
}

pub trait File: Debug + Send + Sync + Seek + Read + Write + 'static {
    
    fn id(&self) -> &PathId;

    fn length(&self) -> Result<u64, Error>;

    fn synchronize(&mut self) -> Result<(), Error>;

    fn close(self) -> Result<(), Error>;
}

pub trait ManagedFileOpener<File>
where
    File: ManagedFile,
{
    
    fn open_for_read(&self, path: impl IntoPathId + Send) -> Result<File, Error>;

    fn open_for_append(&self, path: impl IntoPathId + Send) -> Result<File, Error>;
}

pub trait FileManager:
    ManagedFileOpener<Self::File> + Default + Clone + Debug + Send + Sync + 'static
{
    
    type File: ManagedFile<Manager = Self>;
    
    type FileHandle: OpenableFile<Self::File> + OperableFile<Self::File>;

    fn resolve_path(&self, path: impl AsRef<Path>, create_if_not_found: bool) -> Option<PathId>;

    fn read(&self, path: impl IntoPathId) -> Result<Self::FileHandle, Error>;

    fn append(&self, path: impl IntoPathId) -> Result<Self::FileHandle, Error>;

    fn file_length(&self, path: impl IntoPathId) -> Result<u64, Error>;

    fn exists(&self, path: impl IntoPathId) -> Result<bool, Error>;

    fn close_handles<F: FnOnce(PathId)>(&self, path: impl IntoPathId, publish_callback: F);

    fn delete(&self, path: impl IntoPathId) -> Result<bool, Error>;

    fn delete_directory(&self, path: impl AsRef<Path>) -> Result<(), Error>;
}

pub trait OpenableFile<F: ManagedFile>: Debug + Sized + Send + Sync {
    
    fn id(&self) -> &PathId;

    fn replace_with<C: FnOnce(PathId)>(
        self,
        replacement: F,
        manager: &F::Manager,
        publish_callback: C,
    ) -> Result<Self, Error>;

    fn close(self) -> Result<(), Error>;
}

pub trait OperableFile<File>
where
    File: ManagedFile,
{
    
    fn execute<Output, Op: FileOp<Output>>(&mut self, operator: Op) -> Output;
}

pub trait FileOp<Output> {
    
    fn execute(self, file: &mut dyn File) -> Output;
}

#[derive(Clone, Debug)]
pub struct PathId {
    id: Option<u64>,
    path: Arc<PathBuf>,
}

impl PathId {
    
    #[must_use]
    pub const fn id(&self) -> Option<u64> {
        self.id
    }

    #[must_use]
    pub fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl Hash for PathId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { panic!("STUB: not implemented") }
}

impl Eq for PathId {}

impl PartialEq for PathId {
    fn eq(&self, other: &Self) -> bool { panic!("STUB: not implemented") }
}

impl PartialEq<Path> for PathId {
    fn eq(&self, other: &Path) -> bool { panic!("STUB: not implemented") }
}

impl Borrow<Path> for PathId {
    fn borrow(&self) -> &Path { panic!("STUB: not implemented") }
}

pub trait IntoPathId {
    
    fn into_path_id(self) -> PathId;
    
    fn path(&self) -> &Path;
    
    fn id(&self) -> Option<u64>;
}

impl<'a> IntoPathId for &'a Path {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl<'a> IntoPathId for &'a PathBuf {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl IntoPathId for PathBuf {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl IntoPathId for Arc<PathBuf> {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl<'a> IntoPathId for &'a Arc<PathBuf> {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl IntoPathId for PathId {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl<'a> IntoPathId for &'a PathId {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl IntoPathId for String {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

impl<'a> IntoPathId for &'a str {
    fn into_path_id(self) -> PathId { panic!("STUB: not implemented") }

    fn id(&self) -> Option<u64> { panic!("STUB: not implemented") }

    fn path(&self) -> &Path { panic!("STUB: not implemented") }
}

#[derive(Default, Clone, Debug)]
pub struct PathIds {
    file_id_counter: Arc<AtomicU64>,
    file_ids: Arc<RwLock<HashSet<PathId>>>,
}

impl PathIds {
    fn file_id_for_path(&self, path: impl IntoPathId, insert_if_not_found: bool) -> Option<PathId> { panic!("STUB: not implemented") }

    fn remove_file_id_for_path(&self, path: impl IntoPathId) -> Option<PathId> { panic!("STUB: not implemented") }

    fn recreate_file_id_for_path(&self, path: impl IntoPathId) -> Option<RecreatedFile<'_>> { panic!("STUB: not implemented") }

    fn remove_file_ids_for_path_prefix(&self, path: &Path) -> Vec<PathId> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct RecreatedFile<'a> {
    
    pub previous_id: PathId,
    
    pub new_id: PathId,
    _guard: RwLockWriteGuard<'a, HashSet<PathId>>,
}
