use super::InlineString;
use super::error::FromUtf8Error;
use crate::collections::deque::InlineDeque;
use crate::collections::error::CapacityError;
use core::str::FromStr;

impl<const N: usize> FromStr for InlineString<N> {
    type Err = CapacityError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut result = Self::new();
        result.push_str(value)?;
        Ok(result)
    }
}

impl<const N: usize> TryFrom<&str> for InlineString<N> {
    type Error = CapacityError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl<const N: usize> TryFrom<&[u8]> for InlineString<N> {
    type Error = FromUtf8Error;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::from_utf8(value)
    }
}

impl<const N: usize, const M: usize> TryFrom<&InlineDeque<u8, M>> for InlineString<N> {
    type Error = FromUtf8Error;

    fn try_from(value: &InlineDeque<u8, M>) -> Result<Self, Self::Error> {
        let mut result = Self::new();
        let (prefix, suffix) = value.as_slices();
        let prefix = str::from_utf8(prefix)?;
        result.push_str(prefix)?;
        let suffix = str::from_utf8(suffix)?;
        result.push_str(suffix)?;
        Ok(result)
    }
}
