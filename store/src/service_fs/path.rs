use std::{fmt::Display, ops::Deref, path::Path};

use tracing::info;
use tux_io_encoding::{
    EncodingError, ReadWithSize, ReadableObjectType, TuxIOType, WritableObjectType,
};
mod store;

#[derive(Debug, thiserror::Error)]
pub enum InvalidPath {
    #[error(
        "Encountered illegal character sequence \"{illegal}\" whilst parsing path segment \"{segment}\""
    )]
    IllegalPart { segment: String, illegal: String },
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PathSegment(pub String);
impl PathSegment {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl AsRef<Path> for PathSegment {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}
impl AsRef<str> for PathSegment {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Display for PathSegment {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl TryFrom<&str> for PathSegment {
    type Error = InvalidPath;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.contains("..") {
            return Err(InvalidPath::IllegalPart {
                segment: value.to_string(),
                illegal: "..".to_string(),
            });
        }
        if value.contains('/') || value.contains('\\') {
            return Err(InvalidPath::IllegalPart {
                segment: value.to_string(),
                illegal: "/ or \\".to_string(),
            });
        }
        Ok(Self(value.to_string()))
    }
}
impl TryFrom<String> for PathSegment {
    type Error = InvalidPath;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.contains("..") {
            return Err(InvalidPath::IllegalPart {
                segment: value.to_string(),
                illegal: "..".to_string(),
            });
        }
        if value.contains('/') || value.contains('\\') {
            return Err(InvalidPath::IllegalPart {
                segment: value.to_string(),
                illegal: "/ or \\".to_string(),
            });
        }
        Ok(Self(value))
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ObjectPath {
    segments: Vec<PathSegment>,
    ends_with_slash: bool,
}
impl Default for ObjectPath {
    fn default() -> Self {
        Self {
            segments: Vec::new(),
            ends_with_slash: false,
        }
    }
}
impl TuxIOType for ObjectPath {
    fn size(&self) -> usize {
        let mut size = 2;
        for segment in &self.segments {
            size += segment.as_str().len();
        }
        if self.ends_with_slash {
            size += 1;
        }
        size
    }
}

impl ReadableObjectType for ObjectPath {
    fn read_size<R: std::io::Read>(
        reader: &mut R,
    ) -> Result<usize, tux_io_encoding::EncodingError> {
        let length = u16::read_from_reader(reader)? as usize;
        Ok(length + 2)
    }

    fn read_from_reader<R: std::io::Read>(
        reader: &mut R,
    ) -> Result<Self, tux_io_encoding::EncodingError>
    where
        Self: Sized,
    {
        let path_str = String::read_from_reader(reader)?;
        ObjectPath::try_from(path_str).map_err(EncodingError::other)
    }
}
impl ReadWithSize for ObjectPath {
    type Size = u16;

    fn read_with_size<R: std::io::Read + std::io::Seek>(
        reader: &mut R,
        size: Self::Size,
    ) -> Result<Self, EncodingError>
    where
        Self: Sized,
    {
        let path_str = String::read_with_size(reader, size)?;
        ObjectPath::try_from(path_str).map_err(EncodingError::other)
    }
}
impl WritableObjectType for ObjectPath {
    fn write_to_writer<W: std::io::Write>(&self, writer: &mut W) -> Result<(), EncodingError> {
        let as_str = self.to_string();
        as_str.write_to_writer(writer)?;
        Ok(())
    }
}

impl Display for ObjectPath {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let path = self
            .segments
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<&str>>()
            .join("/");
        if self.ends_with_slash {
            write!(f, "{}/", path)
        } else {
            write!(f, "{}", path)
        }
    }
}
impl ObjectPath {
    pub fn segments(&self) -> &[PathSegment] {
        &self.segments
    }
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }
    pub fn last_segment(&self) -> Option<&PathSegment> {
        self.segments.last()
    }
    pub fn ends_with_slash(&self) -> bool {
        self.ends_with_slash
    }
    pub fn iter(&self) -> std::slice::Iter<'_, PathSegment> {
        self.segments.iter()
    }
    pub fn starts_with(&self, other: &ObjectPath) -> bool {
        // TODO: implement without string conversion
        let other_str = other.to_string();
        let self_str = self.to_string();
        self_str.starts_with(&other_str)
    }
}
impl IntoIterator for ObjectPath {
    type Item = PathSegment;
    type IntoIter = std::vec::IntoIter<PathSegment>;

    fn into_iter(self) -> Self::IntoIter {
        self.segments.into_iter()
    }
}
impl<'a> IntoIterator for &'a ObjectPath {
    type Item = &'a PathSegment;
    type IntoIter = std::slice::Iter<'a, PathSegment>;

    fn into_iter(self) -> Self::IntoIter {
        self.segments.iter()
    }
}
impl TryFrom<&str> for ObjectPath {
    type Error = InvalidPath;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let ends_with_slash = value.ends_with('/') || value.ends_with('\\');
        let split = value.split('/');
        let mut segments = Vec::new();
        for part in split {
            if part.is_empty() {
                continue;
            }
            let split_again = part.split('\\');
            for part in split_again {
                if part.is_empty() {
                    continue;
                }
                let segment = PathSegment::try_from(part)?;
                segments.push(segment);
            }
        }
        Ok(Self {
            segments,
            ends_with_slash,
        })
    }
}
impl TryFrom<String> for ObjectPath {
    type Error = InvalidPath;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let ends_with_slash = value.ends_with('/') || value.ends_with('\\');
        let split = value.split('/');
        let mut segments = Vec::new();
        for part in split {
            if part.is_empty() {
                continue;
            }
            let split_again = part.split('\\');
            for part in split_again {
                if part.is_empty() {
                    continue;
                }
                let segment = PathSegment::try_from(part)?;
                segments.push(segment);
            }
        }
        Ok(Self {
            segments,
            ends_with_slash,
        })
    }
}

#[cfg(test)]
mod test {
    use anyhow::Context;

    use crate::service_fs::path::{ObjectPath, PathSegment};

    #[test]
    fn tests() -> anyhow::Result<()> {
        let tests = vec![
            "//foo/bar\\baz//",
            "/foo/bar/baz",
            "/foo\\bar\\baz",
            "foo/bar/baz/",
        ];
        let segments: Vec<PathSegment> = vec![
            "foo".to_string().try_into()?,
            "bar".to_string().try_into()?,
            "baz".to_string().try_into()?,
        ];
        for test in tests {
            let path = ObjectPath::try_from(test.to_string())
                .context(format!("Failed to parse path from string: {}", test))?;
            assert_eq!(
                path.segments.len(),
                3,
                "Unexpected number of segments {:?}",
                test
            );
            assert_eq!(
                path.segments, segments,
                "Unexpected segments for {:?}",
                test
            );
        }

        Ok(())
    }
}
