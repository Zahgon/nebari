use std::{
    collections::HashMap,
    io::{self, SeekFrom},
    ops::Neg,
    path::{Path, PathBuf},
    sync::{Arc, Weak},
};

use once_cell::sync::Lazy;
use parking_lot::{Mutex, RwLock};

use super::{FileManager, FileOp, ManagedFile, OpenableFile};
use crate::{
    error::Error,
    io::{File, IntoPathId, ManagedFileOpener, OperableFile, PathId, PathIds},
    ErrorKind,
};

type FileBuffer = Arc<RwLock<Vec<u8>>>;

#[derive(Clone)]
pub struct MemoryFile {
    id: PathId,
    buffer: FileBuffer,
    position: usize,
}

impl std::fmt::Debug for MemoryFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

type OpenBuffers = Arc<Mutex<HashMap<Arc<PathBuf>, Weak<RwLock<Vec<u8>>>>>>;
static OPEN_BUFFERS: Lazy<OpenBuffers> = Lazy::new(Arc::default);

#[allow(clippy::needless_pass_by_value)]
fn lookup_buffer(path: &PathId, create_if_not_found: bool) -> Option<Arc<RwLock<Vec<u8>>>> { panic!("STUB: not implemented") }

impl ManagedFile for MemoryFile {
    type Manager = MemoryFileManager;
}

#[allow(clippy::cast_possible_truncation)]
impl super::File for MemoryFile {
    fn id(&self) -> &PathId { panic!("STUB: not implemented") }

    fn length(&self) -> Result<u64, Error> { panic!("STUB: not implemented") }

    fn synchronize(&mut self) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn close(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

pub struct MemoryFileOpener;

impl ManagedFileOpener<MemoryFile> for MemoryFileOpener {
    fn open_for_read(&self, path: impl IntoPathId + Send) -> Result<MemoryFile, Error> { panic!("STUB: not implemented") }

    fn open_for_append(&self, path: impl IntoPathId + Send) -> Result<MemoryFile, Error> { panic!("STUB: not implemented") }
}

impl std::io::Seek for MemoryFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> { panic!("STUB: not implemented") }
}

impl std::io::Read for MemoryFile {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> { panic!("STUB: not implemented") }
}

impl std::io::Write for MemoryFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> { panic!("STUB: not implemented") }

    fn flush(&mut self) -> io::Result<()> { panic!("STUB: not implemented") }
}

#[derive(Debug, Default, Clone)]
pub struct MemoryFileManager {
    file_ids: PathIds,
    open_files: Arc<Mutex<HashMap<u64, FileBuffer>>>,
}

impl MemoryFileManager {
    fn lookup_file(
        &self,
        path: impl IntoPathId,
        create_if_needed: bool,
    ) -> Result<Option<MemoryFile>, Error> { panic!("STUB: not implemented") }

    fn forget_file(&self, path: PathId) -> bool { panic!("STUB: not implemented") }
}

impl FileManager for MemoryFileManager {
    type File = MemoryFile;
    type FileHandle = OpenMemoryFile;

    fn resolve_path(&self, path: impl AsRef<Path>, create_if_not_found: bool) -> Option<PathId> { panic!("STUB: not implemented") }

    fn read(&self, path: impl IntoPathId) -> Result<Self::FileHandle, Error> { panic!("STUB: not implemented") }

    fn append(&self, path: impl IntoPathId) -> Result<Self::FileHandle, Error> { panic!("STUB: not implemented") }

    fn file_length(&self, path: impl IntoPathId) -> Result<u64, Error> { panic!("STUB: not implemented") }

    fn exists(&self, path: impl IntoPathId) -> Result<bool, Error> { panic!("STUB: not implemented") }

    fn close_handles<F: FnOnce(PathId)>(&self, path: impl IntoPathId, publish_callback: F) { panic!("STUB: not implemented") }

    fn delete(&self, path: impl IntoPathId) -> Result<bool, Error> { panic!("STUB: not implemented") }

    fn delete_directory(&self, path: impl AsRef<Path>) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl ManagedFileOpener<MemoryFile> for MemoryFileManager {
    fn open_for_read(&self, path: impl IntoPathId + Send) -> Result<MemoryFile, Error> { panic!("STUB: not implemented") }

    fn open_for_append(&self, path: impl IntoPathId + Send) -> Result<MemoryFile, Error> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct OpenMemoryFile {
    file: MemoryFile,
    manager: MemoryFileManager,
}

impl OpenableFile<MemoryFile> for OpenMemoryFile {
    fn id(&self) -> &PathId { panic!("STUB: not implemented") }

    fn replace_with<C: FnOnce(PathId)>(
        self,
        replacement: MemoryFile,
        manager: &MemoryFileManager,
        publish_callback: C,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    fn close(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl OperableFile<MemoryFile> for OpenMemoryFile {
    fn execute<Output, Op: FileOp<Output>>(&mut self, operator: Op) -> Output { panic!("STUB: not implemented") }
}
