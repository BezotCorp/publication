use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PublicationState {
    Absent,
    Partial,
    Complete,
    Invalid,
}

impl fmt::Display for PublicationState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Absent => "absent",
            Self::Partial => "partial",
            Self::Complete => "complete",
            Self::Invalid => "invalid",
        })
    }
}
