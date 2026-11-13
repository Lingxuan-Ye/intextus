#![allow(clippy::missing_safety_doc)]
#![no_std]

pub use self::collections::deque::InlineDeque;
pub use self::collections::vec::InlineVec;
pub use self::string::InlineString;

pub mod collections;
pub mod string;

mod buf;
