use std::fmt;
use std::io;

pub type SysResult<T> = Result<T, SysError>;

#[derive(Debug)]
pub enum SysError {
    InvalidInput(String),
    PermissionDenied(String),
    Io(io::Error),
    CommandFailed(String),
    NotSupported(String),
}

impl fmt::Display for SysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "Geçersiz girdi: {msg}"),
            Self::PermissionDenied(msg) => write!(f, "Yetki reddedildi: {msg}"),
            Self::Io(err) => write!(f, "Giriş/çıkış hatası: {err}"),
            Self::CommandFailed(msg) => write!(f, "Komut başarısız: {msg}"),
            Self::NotSupported(msg) => write!(f, "Desteklenmiyor: {msg}"),
        }
    }
}

impl std::error::Error for SysError {}

impl From<io::Error> for SysError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
