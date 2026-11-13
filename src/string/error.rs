use crate::collections::error::CapacityExceeded;
use core::char::DecodeUtf16Error;
use core::error;
use core::fmt;
use core::str::Utf8Error;

#[derive(PartialEq, Eq)]
pub struct Error<T = ()> {
    kind: ErrorKind,
    value: T,
}

impl<T> Error<T> {
    pub const fn kind(&self) -> &ErrorKind {
        &self.kind
    }

    pub fn into_value(self) -> T {
        self.value
    }
}

impl Error {
    pub(super) const fn utf8_error(error: Utf8Error) -> Self {
        let kind = ErrorKind::Utf8Error(error);
        let value = ();
        Self { kind, value }
    }

    pub(super) const fn utf16_error(error: DecodeUtf16Error) -> Self {
        let kind = ErrorKind::Utf16Error(error);
        let value = ();
        Self { kind, value }
    }

    pub(super) const fn not_char_boundary(index: usize) -> Self {
        let error = NotCharBoundary { index };
        let kind = ErrorKind::NotCharBoundary(error);
        let value = ();
        Self { kind, value }
    }

    pub(super) const fn capacity_exceeded() -> Self {
        let error = CapacityExceeded;
        let kind = ErrorKind::CapacityExceeded(error);
        let value = ();
        Self { kind, value }
    }

    pub(super) const fn with_value<T>(self, value: T) -> Error<T> {
        let kind = self.kind;
        Error { kind, value }
    }
}

impl<T> fmt::Debug for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Error")
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

impl<T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind.fmt(f)
    }
}

impl<T> error::Error for Error<T> {}

#[derive(PartialEq, Eq)]
pub enum ErrorKind {
    Utf8Error(Utf8Error),
    Utf16Error(DecodeUtf16Error),
    NotCharBoundary(NotCharBoundary),
    CapacityExceeded(CapacityExceeded),
}

impl fmt::Debug for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Utf8Error(error) => error.fmt(f),
            Self::Utf16Error(error) => error.fmt(f),
            Self::NotCharBoundary(error) => error.fmt(f),
            Self::CapacityExceeded(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Utf8Error(error) => error.fmt(f),
            Self::Utf16Error(error) => error.fmt(f),
            Self::NotCharBoundary(error) => error.fmt(f),
            Self::CapacityExceeded(error) => error.fmt(f),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct NotCharBoundary {
    index: usize,
}

impl fmt::Display for NotCharBoundary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "index {index} is not a char boundary",
            index = self.index,
        )
    }
}

impl error::Error for NotCharBoundary {}
