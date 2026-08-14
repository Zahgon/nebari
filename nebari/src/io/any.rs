use std::{
    io::{Read, Seek, Write},
    path::Path,
};

use crate::io::{
    fs::{OpenStdFile, StdFile, StdFileManager},
    memory::{MemoryFile, MemoryFileManager, OpenMemoryFile},
    FileManager, FileOp, IntoPathId, ManagedFile, ManagedFileOpener, OpenableFile, OperableFile,
    PathId,
};

#[derive(Debug)]
pub enum AnyFile {
    
    Std(StdFile),
    
    Memory(MemoryFile),
}

impl ManagedFile for AnyFile {
    type Manager = AnyFileManager;
}

impl super::File for AnyFile {
    fn id(&self) -> &PathId { panic!("STUB: not implemented") }

    fn length(&self) -> Result<u64, crate::Error> { panic!("STUB: not implemented") }

    fn close(self) -> Result<(), crate::Error> { panic!("STUB: not implemented") }

    fn synchronize(&mut self) -> Result<(), crate::Error> { panic!("STUB: not implemented") }
}

impl Write for AnyFile {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { panic!("STUB: not implemented") }

    fn flush(&mut self) -> std::io::Result<()> { panic!("STUB: not implemented") }
}

impl Read for AnyFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> { panic!("STUB: not implemented") }
}

impl Seek for AnyFile {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone)]
pub enum AnyFileManager {
    
    Std(StdFileManager),
    
    Memory(MemoryFileManager),
}

impl AnyFileManager {
    
    #[must_use]
    pub fn std() -> Self { panic!("STUB: not implemented") }

    #[must_use]
    pub fn memory() -> Self { panic!("STUB: not implemented") }
}

impl FileManager for AnyFileManager {
    type File = AnyFile;
    type FileHandle = AnyFileHandle;

    fn resolve_path(&self, path: impl AsRef<Path>, create_if_not_found: bool) -> Option<PathId> { panic!("STUB: not implemented") }

    fn read(&self, path: impl IntoPathId) -> Result<Self::FileHandle, crate::Error> { panic!("STUB: not implemented") }

    fn append(&self, path: impl IntoPathId) -> Result<Self::FileHandle, crate::Error> { panic!("STUB: not implemented") }

    fn close_handles<F: FnOnce(PathId)>(&self, path: impl IntoPathId, publish_callback: F) { panic!("STUB: not implemented") }

    fn delete(&self, path: impl IntoPathId) -> Result<bool, crate::Error> { panic!("STUB: not implemented") }

    fn delete_directory(&self, path: impl AsRef<Path>) -> Result<(), crate::Error> { panic!("STUB: not implemented") }

    fn exists(&self, path: impl IntoPathId) -> Result<bool, crate::Error> { panic!("STUB: not implemented") }

    fn file_length(&self, path: impl IntoPathId) -> Result<u64, crate::Error> { panic!("STUB: not implemented") }
}

impl ManagedFileOpener<AnyFile> for AnyFileManager {
    fn open_for_read(&self, path: impl IntoPathId + Send) -> Result<AnyFile, crate::Error> { panic!("STUB: not implemented") }

    fn open_for_append(&self, path: impl IntoPathId + Send) -> Result<AnyFile, crate::Error> { panic!("STUB: not implemented") }
}

impl Default for AnyFileManager {
    fn default() -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub enum AnyFileHandle {
    
    Std(OpenStdFile),
    
    Memory(OpenMemoryFile),
}

impl OpenableFile<AnyFile> for AnyFileHandle {
    fn id(&self) -> &PathId { panic!("STUB: not implemented") }

    fn replace_with<C: FnOnce(PathId)>(
        self,
        replacement: AnyFile,
        manager: &<AnyFile as ManagedFile>::Manager,
        publish_callback: C,
    ) -> Result<Self, crate::Error> { panic!("STUB: not implemented") }

    fn close(self) -> Result<(), crate::Error> { panic!("STUB: not implemented") }
}

impl OperableFile<AnyFile> for AnyFileHandle {
    fn execute<Output, Op: FileOp<Output>>(&mut self, operator: Op) -> Output { panic!("STUB: not implemented") }
}
