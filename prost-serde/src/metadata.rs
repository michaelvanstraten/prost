use serde::{Deserialize, Serialize};

#[repr(transparent)]
pub struct FieldMetadata<const ENCODING: u8, const TAG: u32, T> {
    inner: T
}

impl<const ENCODING: u8, const TAG: u32, T> FieldMetadata<ENCODING, TAG, T> {
    fn new(inner: T) -> Self {
        Self { inner }
    }
}

pub trait Metadata {
    fn encoding() -> Option<u8>;
    fn tag() -> Option<u32>;
}

impl<T: ?Sized> Metadata for T {
    default fn encoding() -> Option<u8> {
        None
    }

    default fn tag() -> Option<u32> {
        None
    }
}

impl<const TAG: u32, const ENCODING: u8, T> Metadata for FieldMetadata<ENCODING, TAG, T> {
    fn encoding() -> Option<u8> {
        Some(ENCODING)
    }

    fn tag() -> Option<u32> {
        Some(TAG)
    }
}

impl<const ENCODING: u8, const TAG: u32, T> Serialize for FieldMetadata<ENCODING, TAG, T> where T: Serialize {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer {
        self.inner.serialize(serializer)
    }
}

impl<'de, const ENCODING: u8, const TAG: u32, T> Deserialize<'de> for FieldMetadata<ENCODING, TAG, T> where T: Deserialize<'de> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de> {
        T::deserialize(deserializer).map(FieldMetadata::new)
    }
}
