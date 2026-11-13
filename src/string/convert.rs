use super::InlineString;
use super::error::Error;
use crate::collections::deque::InlineDeque;
use crate::collections::vec::InlineVec;

impl<const N: usize> TryFrom<&str> for InlineString<N> {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut result = Self::new();
        result.push_str(value)?;
        Ok(result)
    }
}

impl<const N: usize> TryFrom<&[u8]> for InlineString<N> {
    type Error = Error;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::from_utf8(value)
    }
}

impl<const N: usize, const M: usize> TryFrom<InlineVec<u8, M>> for InlineString<N> {
    type Error = Error<InlineVec<u8, M>>;

    fn try_from(value: InlineVec<u8, M>) -> Result<Self, Self::Error> {
        let bytes = value.as_slice();
        Self::from_utf8(bytes).map_err(|error| error.with_value(value))
    }
}

impl<const N: usize, const M: usize> TryFrom<InlineDeque<u8, M>> for InlineString<N> {
    type Error = Error<InlineDeque<u8, M>>;

    fn try_from(value: InlineDeque<u8, M>) -> Result<Self, Self::Error> {
        let mut result = Self::new();
        let (prefix, suffix) = value.as_slices();
        if let Err(error) = result.push_utf8(prefix) {
            let error = error.with_value(value);
            return Err(error);
        }
        if let Err(error) = result.push_utf8(suffix) {
            let error = error.with_value(value);
            return Err(error);
        }
        Ok(result)
    }
}
