#![forbid(unsafe_code)]

//! Framework independent contracts shared by the desktop shell and future adapters.

pub mod contracts;
pub mod error;

pub use contracts::*;
pub use error::*;
