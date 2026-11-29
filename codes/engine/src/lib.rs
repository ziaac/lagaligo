//! Pure orthography engine. No I/O, no network, no database, no clock, no randomness.
//! Skeleton only: features arrive in later tasks of the orthography-engine spec.

/// Version of the engine crate, as built.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_not_empty() {
        assert!(!version().is_empty());
    }
}
