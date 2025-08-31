use std::{fmt::Display, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;
// TODO: Define Ordering

macro_rules! unit {
    (
        $($name:ident {
            key: $key:literal,
            value_in_bytes: $value_in_bytes:expr,
        }),*
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum StorageUnit {
            $(
                $name
            ),*
        }
        impl StorageUnit {
            pub fn key(&self) -> &str {
                match self {
                    $(StorageUnit::$name => $key),*
                }
            }

            pub fn value_in_bytes(&self) -> usize {
                match self {
                    $(StorageUnit::$name => $value_in_bytes),*
                }
            }
        }
        impl std::fmt::Display for StorageUnit {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.key())
            }
        }

    };
}
unit! {
    Byte{
        key: "B",
        value_in_bytes: 1,
    },
    Kilobyte{
        key: "KB",
        value_in_bytes: 1000,
    },
    Kibibyte{
        key: "KiB",
        value_in_bytes: 1024,
    },
    Megabyte{
        key: "MB",
        value_in_bytes: 1000^2,
    },
    Mebibyte{
        key: "MiB",
        value_in_bytes: 1024^2,
    },
    Gigabyte{
        key: "GB",
        value_in_bytes: 1000^3,
    },
    Gibibyte{
        key: "GiB",
        value_in_bytes: 1024^3,
    },
    Terabyte{
        key: "TB",
        value_in_bytes: 1000^4,
    },
    Tebibyte{
        key: "TiB",
        value_in_bytes: 1024^4,
    }
}
#[derive(Debug, Clone, Error)]
pub enum InvalidSize {
    #[error("Invalid Unit")]
    InvalidUnit,
    #[error(transparent)]
    InvalidNumber(#[from] std::num::ParseIntError),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub value: usize,
    pub unit: StorageUnit,
}
impl Size {
    pub fn new(value: usize, unit: StorageUnit) -> Self {
        Self { value, unit }
    }

    pub fn to_bytes(&self) -> usize {
        self.value * self.unit.value_in_bytes()
    }
}
impl Display for Size {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.value, self.unit)
    }
}
impl FromStr for Size {
    type Err = InvalidSize;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (value, unit) = s.split_at(s.len() - 2);
        let value = value.parse()?;
        let unit = match unit {
            "B" => StorageUnit::Byte,
            "KB" => StorageUnit::Kilobyte,
            "KiB" => StorageUnit::Kibibyte,
            "MB" => StorageUnit::Megabyte,
            "MiB" => StorageUnit::Mebibyte,
            "GB" => StorageUnit::Gigabyte,
            "GiB" => StorageUnit::Gibibyte,
            "TB" => StorageUnit::Terabyte,
            "TiB" => StorageUnit::Tebibyte,
            _ => return Err(InvalidSize::InvalidUnit),
        };
        Ok(Size::new(value, unit))
    }
}
impl Serialize for Size {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let value = self.to_string();
        serializer.serialize_str(&value)
    }
}
impl<'de> Deserialize<'de> for Size {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}
