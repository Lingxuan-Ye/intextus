use core::error;
use core::fmt;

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
    pub(super) const fn index_out_of_bounds(index: usize, upper: UpperBound) -> Self {
        let error = IndexOutOfBounds { index, upper };
        let kind = ErrorKind::IndexOutOfBounds(error);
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
    IndexOutOfBounds(IndexOutOfBounds),
    CapacityExceeded(CapacityExceeded),
}

impl fmt::Debug for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IndexOutOfBounds(error) => error.fmt(f),
            Self::CapacityExceeded(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IndexOutOfBounds(error) => error.fmt(f),
            Self::CapacityExceeded(error) => error.fmt(f),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct IndexOutOfBounds {
    index: usize,
    upper: UpperBound,
}

impl fmt::Display for IndexOutOfBounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.upper {
            UpperBound::Included(upper) => {
                write!(
                    f,
                    "index out of bounds: index {index} is not in 0..={upper}",
                    index = self.index,
                )
            }
            UpperBound::Excluded(upper) => {
                write!(
                    f,
                    "index out of bounds: index {index} is not in 0..{upper}",
                    index = self.index,
                )
            }
        }
    }
}

impl error::Error for IndexOutOfBounds {}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum UpperBound {
    Included(usize),
    Excluded(usize),
}

#[derive(Debug, PartialEq, Eq)]
pub struct CapacityExceeded;

impl fmt::Display for CapacityExceeded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("capacity exceeded")
    }
}

impl error::Error for CapacityExceeded {}
