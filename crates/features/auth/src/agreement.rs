use analytify_platform::{self as platform, Store};
use analytify_settings::AGREEMENT_VERSION;

const KEY: &str = "agreement";

/// Whether the current version of the terms was accepted on this device.
pub fn is_accepted() -> bool {
    platform::read(Store::Device, KEY).is_some_and(|saved| is_current(&saved))
}

/// Remembers version and time on this device only. No account is created for this.
pub fn accept() {
    let now = platform::now();
    let entry = format!("{AGREEMENT_VERSION} {}T{}", now.date, now.clock());
    let _ = platform::write(Store::Device, KEY, &entry);
}

fn is_current(saved: &str) -> bool {
    saved.split(' ').next() == Some(AGREEMENT_VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_terms_have_to_be_accepted_again() {
        assert!(is_current(&format!("{AGREEMENT_VERSION} 2026-05-14T12:00")));
        assert!(!is_current("0.0 2026-05-14T12:00"));
        assert!(!is_current(""));
    }
}
