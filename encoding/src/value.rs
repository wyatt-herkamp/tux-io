use tux_io_encoding_macros::ValueEnum;

use crate::time::{RawDate, RawDateTime, RawTime};
use crate::{
    ConstTypedObjectType, EncodingError, ReadableObjectType, TuxIOType, WritableObjectType,
};
#[derive(Debug, Clone, PartialEq, ValueEnum)]
pub enum ValueType {
    String(String),
    Bytes(Vec<u8>),
    Bool(bool),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    Date(RawDate),
    Time(RawTime),
    RawDateTime(RawDateTime),
}
impl From<ValueType> for Option<RawDateTime> {
    fn from(value: ValueType) -> Self {
        match value {
            ValueType::RawDateTime(dt) => Some(dt),
            _ => None,
        }
    }
}
