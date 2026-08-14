use std::{
    array::TryFromSliceError,
    convert::Infallible,
    fmt::{Debug, Display},
};

use backtrace::Backtrace;
use parking_lot::{Mutex, MutexGuard};
use thiserror::Error;

use crate::AbortError;

pub struct Error {
    
    pub kind: ErrorKind,

    backtrace: Mutex<Backtrace>,
}

impl Error {
    pub(crate) fn data_integrity(error: impl Into<Self>) -> Self { panic!("STUB: not implemented") }

    pub fn backtrace(&self) -> MutexGuard<'_, Backtrace> { panic!("STUB: not implemented") }

    fn format_backtrace_frames(&self) -> Vec<String> { panic!("STUB: not implemented") }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { panic!("STUB: not implemented") }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Self { panic!("STUB: not implemented") }
}

impl From<AbortError<Infallible>> for Error {
    fn from(ae: AbortError<Infallible>) -> Self { panic!("STUB: not implemented") }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self { panic!("STUB: not implemented") }
}

impl From<&'static str> for Error {
    fn from(message: &'static str) -> Self { panic!("STUB: not implemented") }
}

impl From<flume::RecvError> for Error {
    fn from(_err: flume::RecvError) -> Self { panic!("STUB: not implemented") }
}

impl<T> From<flume::SendError<T>> for Error {
    fn from(_err: flume::SendError<T>) -> Self { panic!("STUB: not implemented") }
}

impl From<String> for Error {
    fn from(message: String) -> Self { panic!("STUB: not implemented") }
}

impl From<TryFromSliceError> for Error {
    fn from(_: TryFromSliceError) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Error)]
#[error(transparent)]
pub enum ErrorKind {
    
    #[error("{0}")]
    Message(String),
    
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("an unrecoverable error with the data on disk has been found: {0}")]
    DataIntegrity(Box<Error>),
    
    #[error("tree name not valid")]
    InvalidTreeName,
    
    #[error("key too large")]
    KeyTooLarge,
    
    #[error("value too large")]
    ValueTooLarge,
    
    #[error("multi-key operation did not have its keys ordered")]
    KeysNotOrdered,
    
    #[error("an internal error occurred: {0}")]
    Internal(InternalError),
    
    #[error("the file has been compacted. reopen the file and try again")]
    TreeCompacted,
    
    #[error("a vault error occurred: {0}")]
    Vault(Box<dyn SendSyncError>),
    
    #[error("transaction pushed out of order")]
    TransactionPushedOutOfOrder,
}

pub trait SendSyncError: std::error::Error + Send + Sync + 'static {}
impl<T> SendSyncError for T where T: std::error::Error + Send + Sync + 'static {}

impl ErrorKind {
    
    pub(crate) fn message<S: Display>(message: S) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn data_integrity(error: impl Into<Error>) -> Self { panic!("STUB: not implemented") }

    #[must_use]
    pub fn is_file_not_found(&self) -> bool { panic!("STUB: not implemented") }
}

impl From<&'static str> for ErrorKind {
    fn from(message: &'static str) -> Self { panic!("STUB: not implemented") }
}

impl From<flume::RecvError> for ErrorKind {
    fn from(_err: flume::RecvError) -> Self { panic!("STUB: not implemented") }
}

impl<T> From<flume::SendError<T>> for ErrorKind {
    fn from(_err: flume::SendError<T>) -> Self { panic!("STUB: not implemented") }
}

impl From<String> for ErrorKind {
    fn from(message: String) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Error)]
pub enum InternalError {
    
    #[error("the b-tree header is too large")]
    HeaderTooLarge,
    
    #[error("the transaction manager has stopped")]
    TransactionManagerStopped,
    
    #[error("an error on an internal channel has occurred")]
    InternalCommunication,
    
    #[error("an unexpected byte length was encountered")]
    IncorrectByteLength,
}
