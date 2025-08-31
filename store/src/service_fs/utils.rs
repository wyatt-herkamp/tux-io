pub static CONTENT_FILE_NAME: &str = "content.tuxio";
pub static DIR_FILE_NAME: &str = "dir.tuxio";
pub static SETTINGS_FILE_NAME: &str = "settings.tuxio";
#[derive(Debug, thiserror::Error)]
pub enum InvalidStoreName {
    #[error("Store name must be between 1 and 64 characters long")]
    Empty,
    #[error("Bucket Names must be less than 64 characters long")]
    TooLong,
    #[error("Store name cannot start with a dash, underscore, or period")]
    InvalidStart(char),
    #[error(
        "Store name can only contain alphanumeric characters, dashes, underscores, and periods"
    )]
    InvalidCharacter { character: char, position: usize },
}
pub struct StoreName(String);
impl TryFrom<String> for StoreName {
    type Error = InvalidStoreName;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(InvalidStoreName::Empty);
        }
        if value.len() > 64 {
            return Err(InvalidStoreName::TooLong);
        }
        if value.starts_with('-') || value.starts_with('_') || value.starts_with('.') {
            return Err(InvalidStoreName::InvalidStart(
                value.chars().next().unwrap(),
            ));
        }
        if let Some((pos, c)) = value
            .chars()
            .enumerate()
            .find(|(_, c)| !c.is_alphanumeric() && *c != '-' && *c != '_' && *c != '.')
        {
            return Err(InvalidStoreName::InvalidCharacter {
                character: c,
                position: pos,
            });
        }
        Ok(StoreName(value))
    }
}

#[cfg(test)]
mod tests {}
