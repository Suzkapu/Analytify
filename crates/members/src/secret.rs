use sha2::{Digest, Sha256};
use std::fmt;

fn hex(bytes: impl AsRef<[u8]>) -> String {
    let digits = bytes.as_ref().iter().map(|byte| format!("{byte:02x}"));
    digits.collect()
}

/// What a device, a link or a scrobbler proves itself with. It is handed out once and only its mark
/// is saved, so a stolen file opens nothing.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret {
    pub text: String,
}

impl Secret {
    /// The bytes have to come from a safe source of chance. They are too long to guess, so the mark
    /// needs no slow calculation as it would for a password.
    pub fn new(chance: [u8; 32]) -> Self {
        Self { text: hex(chance) }
    }

    pub(crate) fn mark(&self) -> String {
        mark(&self.text)
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Secret").finish_non_exhaustive()
    }
}

/// What a secret is saved and looked up as.
pub fn mark(secret: &str) -> String {
    hex(Sha256::digest(secret))
}
