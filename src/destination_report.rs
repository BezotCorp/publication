use crate::publication_state::PublicationState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DestinationReport {
    destination: String,
    state: PublicationState,
    diagnostics: Vec<String>,
}

impl DestinationReport {
    pub(crate) fn new(
        destination: impl Into<String>,
        state: PublicationState,
        diagnostics: Vec<String>,
    ) -> Self {
        Self {
            destination: destination.into(),
            state,
            diagnostics,
        }
    }

    pub(crate) fn destination(&self) -> &str {
        &self.destination
    }

    pub(crate) fn state(&self) -> PublicationState {
        self.state
    }

    pub(crate) fn diagnostics(&self) -> &[String] {
        &self.diagnostics
    }
}
