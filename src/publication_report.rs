use crate::{destination_report::DestinationReport, publication_state::PublicationState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PublicationReport {
    destinations: Vec<DestinationReport>,
}

impl PublicationReport {
    pub(crate) fn new(destinations: Vec<DestinationReport>) -> Result<Self, String> {
        if destinations.is_empty() {
            return Err("At least one publication destination is required".into());
        }

        let mut names = std::collections::HashSet::new();

        for destination in &destinations {
            let name = destination.destination();

            if name.trim().is_empty() {
                return Err("Publication destination cannot be empty".into());
            }

            if !names.insert(name) {
                return Err(format!("Duplicate publication destination: {name}"));
            }
        }

        Ok(Self { destinations })
    }

    pub(crate) fn destinations(&self) -> &[DestinationReport] {
        &self.destinations
    }

    pub(crate) fn state(&self) -> PublicationState {
        if self
            .destinations
            .iter()
            .any(|report| report.state() == PublicationState::Invalid)
        {
            return PublicationState::Invalid;
        }

        if self
            .destinations
            .iter()
            .all(|report| report.state() == PublicationState::Complete)
        {
            return PublicationState::Complete;
        }

        if self
            .destinations
            .iter()
            .all(|report| report.state() == PublicationState::Absent)
        {
            return PublicationState::Absent;
        }

        PublicationState::Partial
    }
}
