#![allow(clippy::missing_safety_doc)]
#![no_std]

pub use self::deque::InlineDeque;
pub use self::string::InlineString;
pub use self::vec::InlineVec;

pub mod deque;
pub mod error;
pub mod string;
pub mod vec;

mod buf;
