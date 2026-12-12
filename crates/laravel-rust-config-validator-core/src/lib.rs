//! Framework-free core for `laravel-rust-config-validator`.
//!
//! Rust port of [`ashallendesign/laravel-config-validator`](https://github.com/ash-jc-allen/laravel-config-validator)
//! v3.0.0. Provides the [`Rule`] builder, [`ValidationRule`] set, [`ConfigValidator`] runner,
//! [`defaults`] ruleset builders, and [`format_validation_report`].
//!
//! Community package, not affiliated with Laravel.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod defaults;
pub mod error;
pub mod rule;
pub mod validator;

pub use error::ConfigValidatorError;
pub use rule::{CustomRuleFn, ENV_LOCAL, ENV_PRODUCTION, ENV_TESTING, Rule, ValidationRule};
pub use validator::{ConfigValidator, format_validation_report};
