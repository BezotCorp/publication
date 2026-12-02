use std::fmt;

#[derive(Debug)]
pub(crate) enum RegistryError {
    Temporary(String),
    Invalid(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Temporary(message) | Self::Invalid(message) => formatter.write_str(message),
        }
    }
}

impl From<RegistryError> for String {
    fn from(error: RegistryError) -> Self {
        error.to_string()
    }
}
