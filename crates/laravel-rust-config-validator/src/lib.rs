//! Rust port of ashallendesign/laravel-config-validator: TODO: one sentence on what laravel-rust-config-validator does.
//!
//! Upstream: <https://github.com/ash-jc-allen/laravel-config-validator>
//!
//! ```
//! assert_eq!(laravel_rust_config_validator::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_config_validator::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
