#![feature(min_specialization)]

mod de;
mod error;
mod ser;
mod metadata;

pub use error::{Error, Result};
pub use ser::Serializer;
