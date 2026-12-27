
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("cannot find file '{file_name}': No such file or directory")]
    FileNotFound { file_name: String },

    #[error("cannot access '{file_name}': Permission denied")]
    PermissionDenied { file_name: String },

    #[error("cannot read '{file_name}': Is a directory")]
    IsADirectory { file_name: String },

    #[error("cannot read '{file_name}': Not a directory")]
    NotADirectory { file_name: String },

    #[error("cannot read '{file_name}': Invalid data (invalid UTF-8)")]
    InvalidData { file_name: String },

    #[error("cannot read '{file_name}': Invalid input")]
    InvalidInput { file_name: String },

    #[error("cannot read '{file_name}': Operation interrupted")]
    Interrupted { file_name: String },

    #[error("cannot read '{file_name}': Unexpected end of file")]
    UnexpectedEof { file_name: String },

    #[error("cannot read '{file_name}': No space left on device")]
    StorageFull { file_name: String },

    #[error("cannot read '{file_name}': Read-only filesystem")]
    ReadOnlyFilesystem { file_name: String },

    #[error("cannot read '{file_name}': File too large")]
    FileTooLarge { file_name: String },

    #[error("cannot read '{file_name}': Resource busy")]
    ResourceBusy { file_name: String },

    #[error("cannot read '{file_name}': Stale network file handle")]
    StaleNetworkFileHandle { file_name: String },


    #[error("cannot read '{file_name}': Operation not supported")]
    Unsupported { file_name: String },

    #[error("cannot read '{file_name}': Not enough memory")]
    OutOfMemory { file_name: String },

    #[error("cannot read '{file_name}': Other I/O error")]
    Other { file_name: String },
}

impl Error {
    pub fn from_io(file_name: &str, error: io::Error) -> Self {
        let file_name = file_name.to_owned();

        match error.kind() {
            io::ErrorKind::NotFound =>
                Self::FileNotFound { file_name },

            io::ErrorKind::PermissionDenied =>
                Self::PermissionDenied { file_name },

            io::ErrorKind::IsADirectory =>
                Self::IsADirectory { file_name },

            io::ErrorKind::NotADirectory =>
                Self::NotADirectory { file_name },

            io::ErrorKind::InvalidData =>
                Self::InvalidData { file_name },

            io::ErrorKind::InvalidInput =>
                Self::InvalidInput { file_name },

            io::ErrorKind::Interrupted =>
                Self::Interrupted { file_name },

            io::ErrorKind::UnexpectedEof =>
                Self::UnexpectedEof { file_name },

            io::ErrorKind::StorageFull =>
                Self::StorageFull { file_name },

            io::ErrorKind::ReadOnlyFilesystem =>
                Self::ReadOnlyFilesystem { file_name },

            io::ErrorKind::FileTooLarge =>
                Self::FileTooLarge { file_name },

            io::ErrorKind::ResourceBusy =>
                Self::ResourceBusy { file_name },

            io::ErrorKind::StaleNetworkFileHandle =>
                Self::StaleNetworkFileHandle { file_name },

            io::ErrorKind::Unsupported =>
                Self::Unsupported { file_name },

            io::ErrorKind::OutOfMemory =>
                Self::OutOfMemory { file_name },

            io::ErrorKind::Other =>
                Self::Other { file_name },

            _ => Self::Other { file_name },
        }
    }
}
