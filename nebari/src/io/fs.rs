use std::{
    collections::{HashMap, VecDeque},
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
    sync::Arc,
};

use parking_lot::Mutex;

use super::{FileManager, FileOp, ManagedFile, OpenableFile};
use crate::{
    error::Error,
    io::{File as _, IntoPathId, ManagedFileOpener, OperableFile, PathId, PathIds},
};

#[derive(Debug)]
pub struct StdFile {
    file: File,
    id: PathId,
}

impl ManagedFile for StdFile {
    type Manager = StdFileManager;
}

impl super::File for StdFile {
    fn id(&self) -> &PathId { panic!("STUB: not implemented") }

    fn length(&self) -> Result<u64, Error> { panic!("STUB: not implemented") }

    fn close(mut self) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn synchronize(&mut self) -> Result<(), crate::Error> { panic!("STUB: not implemented") }
}

pub struct StdFileOpener;

impl ManagedFileOpener<StdFile> for StdFileOpener {
    fn open_for_read(&self, path: impl IntoPathId + Send) -> Result<StdFile, Error> { panic!("STUB: not implemented") }

    fn open_for_append(&self, path: impl IntoPathId + Send) -> Result<StdFile, Error> { panic!("STUB: not implemented") }
}

impl Seek for StdFile {
    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self,)))]
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> { panic!("STUB: not implemented") }
}

impl Write for StdFile {
    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self, buf)))]
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self)))]
    fn flush(&mut self) -> std::io::Result<()> { panic!("STUB: not implemented") }
}

impl Read for StdFile {
    #[cfg_attr(feature = "tracing", tracing::instrument(skip(self, buf)))]
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> { panic!("STUB: not implemented") }
}

#[derive(Debug, Default, Clone)]
pub struct StdFileManager {
    file_ids: PathIds,
    open_files: Arc<Mutex<HashMap<u64, FileSlot>>>,
    reader_files: Arc<Mutex<HashMap<u64, VecDeque<StdFile>>>>,
}

#[derive(Debug)]
enum FileSlot {
    Available(StdFile),
    Taken,
    Waiting(flume::Sender<StdFile>),
}

impl FileManager for StdFileManager {
    type File = StdFile;
    type FileHandle = OpenStdFile;

    fn resolve_path(&self, path: impl AsRef<Path>, create_if_not_found: bool) -> Option<PathId> { panic!("STUB: not implemented") }

    fn read(&self, path: impl IntoPathId) -> Result<Self::FileHandle, Error> { panic!("STUB: not implemented") }

    fn append(&self, path: impl IntoPathId) -> Result<Self::FileHandle, Error> { panic!("STUB: not implemented") }

    fn file_length(&self, path: impl IntoPathId) -> Result<u64, Error> { panic!("STUB: not implemented") }

    fn exists(&self, path: impl IntoPathId) -> Result<bool, crate::Error> { panic!("STUB: not implemented") }

    fn close_handles<F: FnOnce(PathId)>(&self, path: impl IntoPathId, publish_callback: F) { panic!("STUB: not implemented") }

    fn delete(&self, path: impl IntoPathId) -> Result<bool, Error> { panic!("STUB: not implemented") }

    fn delete_directory(&self, path: impl AsRef<Path>) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl ManagedFileOpener<StdFile> for StdFileManager {
    fn open_for_read(&self, path: impl IntoPathId + Send) -> Result<StdFile, Error> { panic!("STUB: not implemented") }

    fn open_for_append(&self, path: impl IntoPathId + Send) -> Result<StdFile, Error> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct OpenStdFile {
    file: Option<StdFile>,
    manager: Option<StdFileManager>,
    reader: bool,
}

impl OpenableFile<StdFile> for OpenStdFile {
    fn id(&self) -> &PathId { panic!("STUB: not implemented") }

    fn replace_with<C: FnOnce(PathId)>(
        self,
        replacement: StdFile,
        manager: &StdFileManager,
        publish_callback: C,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    fn close(self) -> Result<(), Error> { panic!("STUB: not implemented") }
}

impl OperableFile<StdFile> for OpenStdFile {
    fn execute<Output, Op: FileOp<Output>>(&mut self, operator: Op) -> Output { panic!("STUB: not implemented") }
}

impl Drop for OpenStdFile {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}
