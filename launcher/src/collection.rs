//! Data collection in the window: the question asked once (and again when what is collected
//! changes), and its section in Settings. Everything goes through `horizon_launcher::telemetry`.
use super::*;
use horizon_launcher::telemetry;
use horizon_telemetry::Consent;

/// What the window keeps about data collection: its saved consent, and the welcome's list.
pub(crate) struct Collection {
    pub consent: Consent,
    pub welcome_scroll: Scrollbar,
}

impl Collection {
    pub fn load() -> Self {
        Self {
            consent: telemetry::consent(),
            welcome_scroll: Scrollbar::default(),
        }
    }
}

impl Launcher {
    /// Whether the question covers the window: never in this fork, which sends nothing.
    pub(crate) fn asking_consent(&self) -> bool {
        false
    }
}
