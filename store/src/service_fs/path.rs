use std::{fmt::Display, ops::Deref, path::Path};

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
