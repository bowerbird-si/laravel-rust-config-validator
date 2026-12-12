//! Error types for configuration validation.
//!
//! PHP equivalents: `AshAllenDesign\ConfigValidator\Exceptions\ConfigValidatorException`,
//! `InvalidConfigValueException`, `NoValidationFilesFoundException`, and
//! `DirectoryNotFoundException`.

use std::collections::BTreeMap;

use thiserror::Error;

/// Errors returned by [`crate::ConfigValidator`].
///
/// Never embeds raw configuration values in error messages so secrets such as application
/// keys or database passwords cannot leak through logs or panic output.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConfigValidatorError {
    /// One or more configuration values failed validation.
    ///
    /// PHP: `AshAllenDesign\ConfigValidator\Exceptions\InvalidConfigValueException`.
    #[error("{first_message}")]
    InvalidConfigValue {
        /// The first validation error message, matching PHP's exception message.
        first_message: String,
        /// All validation error messages grouped by dotted config key (e.g. `app.url`).
        errors: BTreeMap<String, Vec<String>>,
    },

    /// No validation rulesets matched the requested filter or none were registered.
    ///
    /// PHP: `AshAllenDesign\ConfigValidator\Exceptions\NoValidationFilesFoundException`.
    #[error("No config validation rulesets were found.")]
    NoRulesetsFound,

    /// One or more requested config sections were not registered.
    ///
    /// PHP: `AshAllenDesign\ConfigValidator\Exceptions\NoValidationFilesFoundException`.
    #[error("No config validation ruleset found for section `{section}`.")]
    UnknownSection {
        /// The requested section name that had no registered ruleset.
        section: String,
    },

    /// A string-encoded validation rule could not be parsed.
    #[error("Invalid validation rule specification `{rule}`: {reason}")]
    InvalidRuleSpec {
        /// The rule specification string that failed to parse.
        rule: String,
        /// Explanation of why parsing failed.
        reason: String,
    },

    /// A typed configuration value could not be serialized for rule evaluation.
    ///
    /// The underlying serializer diagnostic is intentionally omitted so custom serializers
    /// cannot leak raw configuration values through error messages.
    #[error("Failed to serialize configuration section `{section}`.")]
    Serialization {
        /// The config section being serialized.
        section: String,
    },
}

impl ConfigValidatorError {
    /// Returns the validation error map when this is [`Self::InvalidConfigValue`].
    #[must_use]
    pub fn errors(&self) -> Option<&BTreeMap<String, Vec<String>>> {
        match self {
            Self::InvalidConfigValue { errors, .. } => Some(errors),
            _ => None,
        }
    }
}
