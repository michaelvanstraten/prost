use bytes::BufMut;
use serde::{ser, Serialize};

use prost::encoding::{encode_key, encode_varint, WireType};

use crate::{error::{Error, Result}, metadata::Metadata};

pub struct Serializer<'ser, B> {
    buf: &'ser mut B,
    next_tag: u32,
}

impl<'ser, B: BufMut> Serializer<'ser, B> {
    fn encode_key(&mut self, wire_type: WireType) {
        // !: return error if over max tag
        encode_key(self.next_tag, wire_type, &mut self.buf);
    }

    fn encode_varint(&mut self, value: u64) {
        // !: return error if over max tag
        encode_varint(value, &mut self.buf);
    }
}

impl<'a, 'ser, B> ser::Serializer for &'a mut Serializer<'ser, B>
where
    B: BufMut,
    'a: 'ser,
{
    type Ok = ();

    type Error = Error;

    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> Result<()> {
        self.encode_key(WireType::Varint);
        // !: optimization for binary packing support
        self.encode_varint(u64::from(v));
        Ok(())
    }

    fn serialize_i8(self, v: i8) -> Result<()> {
        self.encode_key(WireType::Varint);
        // !: optimization for binary packing support
        self.encode_varint(((v << 1) ^ (v >> 7)) as u8 as u64);
        Ok(())
    }

    fn serialize_i16(self, v: i16) -> Result<()> {
        self.encode_key(WireType::Varint);
        // !: optimization for binary packing support
        self.encode_varint(((v << 1) ^ (v >> 15)) as u16 as u64);
        Ok(())
    }

    fn serialize_i32(self, v: i32) -> Result<()> {
        self.encode_key(WireType::Varint);
        // !: optimization for binary packing support
        self.encode_varint(((v << 1) ^ (v >> 31)) as u32 as u64);
        Ok(())
    }

    fn serialize_i64(self, v: i64) -> Result<()> {
        self.encode_key(WireType::Varint);
        self.encode_varint(((v << 1) ^ (v >> 63)) as u64);
        Ok(())
    }

    fn serialize_u8(self, v: u8) -> Result<()> {
        self.encode_key(WireType::Varint);
        // !: optimization for binary packing support
        self.encode_varint(u64::from(v));
        Ok(())
    }

    fn serialize_u16(self, v: u16) -> Result<()> {
        self.encode_key(WireType::Varint);
        // !: optimization for binary packing support
        self.encode_varint(u64::from(v));
        Ok(())
    }

    fn serialize_u32(self, v: u32) -> Result<()> {
        self.encode_key(WireType::Varint);
        // !: optimization for binary packing support
        self.encode_varint(u64::from(v));
        Ok(())
    }

    fn serialize_u64(self, v: u64) -> Result<()> {
        self.encode_key(WireType::Varint);
        self.encode_varint(v);
        Ok(())
    }

    fn serialize_f32(self, v: f32) -> Result<()> {
        self.encode_key(WireType::ThirtyTwoBit);
        self.buf.put_f32_le(v);
        Ok(())
    }

    fn serialize_f64(self, v: f64) -> Result<()> {
        self.encode_key(WireType::SixtyFourBit);
        self.buf.put_f64_le(v);
        Ok(())
    }

    fn serialize_char(self, v: char) -> Result<()> {
        todo!()
    }

    fn serialize_str(self, v: &str) -> Result<()> {
        self.serialize_bytes(v.as_bytes())
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<()> {
        self.encode_key(WireType::LengthDelimited);
        self.encode_varint(v.len() as u64);
        self.buf.put(v);
        Ok(())
    }

    fn serialize_none(self) -> Result<()> {
        Ok(())
    }

    fn serialize_some<T>(self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<()> {
        todo!()
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<()> {
        todo!()
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<()> {
        todo!()
    }

    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
        todo!()
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple> {
        todo!()
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        todo!()
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        todo!()
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
        todo!()
    }

    fn serialize_struct(self, _name: &'static str, len: usize) -> Result<Self::SerializeStruct> {
        todo!()
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        todo!()
    }
}

impl<'a, 'ser, B> ser::SerializeSeq for &'a mut Serializer<'ser, B>
where
    B: BufMut,
{
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn end(self) -> Result<()> {
        todo!()
    }
}

impl<'a, 'ser, B> ser::SerializeTuple for &'a mut Serializer<'ser, B>
where
    B: BufMut,
{
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn end(self) -> Result<()> {
        todo!()
    }
}

impl<'a, 'ser, B> ser::SerializeTupleStruct for &'a mut Serializer<'ser, B>
where
    B: BufMut,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn end(self) -> Result<()> {
        todo!()
    }
}

impl<'a, 'ser, B> ser::SerializeTupleVariant for &'a mut Serializer<'ser, B>
where
    B: BufMut,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn end(self) -> Result<()> {
        todo!()
    }
}

impl<'a, 'ser, B> ser::SerializeMap for &'a mut Serializer<'ser, B>
where
    B: BufMut,
{
    type Ok = ();
    type Error = Error;

    fn serialize_key<T>(&mut self, key: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn end(self) -> Result<()> {
        todo!()
    }
}

impl<'a, 'ser, B> ser::SerializeStruct for &'a mut Serializer<'ser, B>
where
    B: BufMut,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        let tag = <T as Metadata>::tag().unwrap_or(todo!());
        let encoding = <T as Metadata>::encoding().unwrap_or(todo!());
    }

    fn end(self) -> Result<()> {
        todo!()
    }
}

impl<'a, 'ser, B> ser::SerializeStructVariant for &'a mut Serializer<'ser, B>
where
    B: BufMut,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        todo!()
    }

    fn end(self) -> Result<()> {
        todo!()
    }
}
