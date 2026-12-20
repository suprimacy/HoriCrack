//! The official SMP address helper, and the top bar's tightness threshold.
use super::*;

/// Whether the Glass top bar should collapse the account chip to icons only.
pub(crate) fn topbar_tight(window_width: f32) -> bool {
    window_width < 1000.
}

/// Normalizes a configured official server address (`links.official_server`), returning `None`
/// when blank.
pub(crate) fn official_smp_address_str(raw: &str) -> Option<&str> {
    let addr = raw.trim();
    (!addr.is_empty()).then_some(addr)
}

impl Launcher {
    /// Configured official server address (`links.official_server`), or `None` when disabled.
    pub(crate) fn official_smp_address(&self) -> Option<&str> {
        official_smp_address_str(&self.links.official_server)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_smp_address_hides_when_empty_or_whitespace() {
        assert_eq!(official_smp_address_str(""), None);
        assert_eq!(official_smp_address_str("   \t\n "), None);
        assert_eq!(
            official_smp_address_str("  play.playhorizon.dev  "),
            Some("play.playhorizon.dev")
        );
    }
}
