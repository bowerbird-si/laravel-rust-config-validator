//! Rust port of [`ashallendesign/laravel-config-validator`](https://github.com/ash-jc-allen/laravel-config-validator)
//! v3.0.0 for Laravel for Rust.
//!
//! Validates application configuration at boot or via the `config:validate` console command,
//! without ever printing raw configuration values in error messages or command output.
//!
//! Community package, not affiliated with Laravel.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod command;
pub mod provider;
pub mod service;

pub use command::ValidateConfigCommand;
pub use laravel_rust_config_validator_core::{
    ConfigValidator, ConfigValidatorError, CustomRuleFn, ENV_LOCAL, ENV_PRODUCTION, ENV_TESTING, Rule,
    ValidationRule, defaults, format_validation_report,
};
pub use provider::ConfigValidatorServiceProvider;
pub use service::AppConfigValidator;
