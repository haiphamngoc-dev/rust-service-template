//! Business rules. Depends on nothing else in this module: no HTTP, no SQL.

mod greeting;

pub use greeting::{Greeting, InvalidName, Name};
