use core::char::DecodeUtf16Error;
use core::error;
use core::fmt;
use core::str::Utf8Error;

pub struct CapacityError<T = ()>(pub T);

impl<T> fmt::Debug for CapacityError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("CapacityError").finish_non_exhaustive()
    }
}

impl<T> fmt::Display for CapacityError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("insufficient capacity")
    }
}

impl<T> error::Error for CapacityError<T> {}

pub enum FromUtf8Error {
    DecodeError(Utf8Error),
    CapacityError(CapacityError),
}

impl From<Utf8Error> for FromUtf8Error {
    fn from(value: Utf8Error) -> Self {
        Self::DecodeError(value)
    }
}

impl From<CapacityError> for FromUtf8Error {
    fn from(value: CapacityError) -> Self {
        Self::CapacityError(value)
    }
}

impl fmt::Debug for FromUtf8Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DecodeError(error) => error.fmt(f),
            Self::CapacityError(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for FromUtf8Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DecodeError(error) => error.fmt(f),
            Self::CapacityError(error) => error.fmt(f),
        }
    }
}

impl error::Error for FromUtf8Error {}

pub enum FromUtf16Error {
    DecodeError(DecodeUtf16Error),
    CapacityError(CapacityError),
}

impl From<DecodeUtf16Error> for FromUtf16Error {
    fn from(value: DecodeUtf16Error) -> Self {
        Self::DecodeError(value)
    }
}

impl From<CapacityError> for FromUtf16Error {
    fn from(value: CapacityError) -> Self {
        Self::CapacityError(value)
    }
}

impl fmt::Debug for FromUtf16Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DecodeError(error) => error.fmt(f),
            Self::CapacityError(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for FromUtf16Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DecodeError(error) => error.fmt(f),
            Self::CapacityError(error) => error.fmt(f),
        }
    }
}

impl error::Error for FromUtf16Error {}

#[cold]
#[cfg_attr(not(panic = "immediate-abort"), inline(never))]
#[track_caller]
#[optimize(size)]
pub(crate) fn index_out_of_bounds(index: usize, len: usize) -> ! {
    panic!("index out of bounds: the len is {len} but the index is {index}");
}

#[cold]
#[cfg_attr(not(panic = "immediate-abort"), inline(never))]
#[track_caller]
#[optimize(size)]
pub(crate) fn not_char_boundary(index: usize) -> ! {
    panic!("index {index} is not a char boundary");
}
