//! Application-level configuration validator service bound into the Laravel container.
//!
//! PHP: `AshAllenDesign\ConfigValidator\Services\ConfigValidator` registered via
//! `ConfigValidatorProvider`.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::config::Config;
use serde::Serialize;
use serde_json::{Map, Value, json};

use laravel_rust_config_validator_core::{
    ConfigValidator, ConfigValidatorError, Rule, format_validation_report,
};

type SectionExtractor = Arc<dyn Fn(&Config) -> Result<Value, ConfigValidatorError> + Send + Sync>;

/// Laravel for Rust service that validates application configuration against registered
/// [`Rule`] sets, either at boot or via the `config:validate` console command.
#[derive(Clone)]
pub struct AppConfigValidator {
    rulesets: BTreeMap<String, Vec<Rule>>,
    extractors: BTreeMap<String, SectionExtractor>,
    extra_values: Map<String, Value>,
    bound_config: Option<Config>,
    validate_on_boot: bool,
}

impl Default for AppConfigValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl AppConfigValidator {
    /// Creates an empty [`AppConfigValidator`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            rulesets: BTreeMap::new(),
            extractors: BTreeMap::new(),
            extra_values: Map::new(),
            bound_config: None,
            validate_on_boot: false,
        }
    }

    /// Registers a ruleset for `section` (e.g. `"app"`, `"mail"`).
    #[must_use]
    pub fn with_ruleset(mut self, section: impl Into<String>, rules: Vec<Rule>) -> Self {
        self.rulesets.insert(section.into(), rules);
        self
    }

    /// Registers multiple rulesets keyed by section name.
    #[must_use]
    pub fn with_rulesets<I, K>(mut self, rulesets: I) -> Self
    where
        I: IntoIterator<Item = (K, Vec<Rule>)>,
        K: Into<String>,
    {
        for (section, rules) in rulesets {
            self.rulesets.insert(section.into(), rules);
        }
        self
    }

    /// Registers a typed [`derive@laravel::config::Section`] extractor so its fields are included
    /// under `section` during validation.
    ///
    /// This is the Rust-native way to validate custom typed config structs at startup.
    #[must_use]
    pub fn with_typed_section<S>(mut self, section: impl Into<String>) -> Self
    where
        S: Serialize + Send + Sync + 'static,
    {
        let section_name = section.into();
        let name_for_err = section_name.clone();
        self.extractors.insert(
            section_name,
            Arc::new(move |cfg: &Config| {
                let Some(section) = cfg.get::<S>() else {
                    return Err(ConfigValidatorError::UnknownSection {
                        section: name_for_err.clone(),
                    });
                };
                serde_json::to_value(section).map_err(|_| ConfigValidatorError::Serialization {
                    section: name_for_err.clone(),
                })
            }),
        );
        self
    }

    /// Inserts static JSON values for a config section (useful in tests or custom adapters).
    #[must_use]
    pub fn with_section_value(mut self, section: impl Into<String>, value: Value) -> Self {
        self.extra_values.insert(section.into(), value);
        self
    }

    /// Enables or disables automatic validation during [`crate::ConfigValidatorServiceProvider`] boot.
    #[must_use]
    pub const fn validate_on_boot(mut self, enabled: bool) -> Self {
        self.validate_on_boot = enabled;
        self
    }

    /// Binds a framework [`Config`] snapshot to this validator instance.
    #[must_use]
    pub fn with_config(mut self, config: Config) -> Self {
        self.bound_config = Some(config);
        self
    }

    /// Returns the bound [`Config`], if registered through [`crate::ConfigValidatorServiceProvider`].
    #[must_use]
    pub fn bound_config(&self) -> Option<&Config> {
        self.bound_config.as_ref()
    }
    /// Returns whether boot-time validation is enabled.
    #[must_use]
    pub const fn validates_on_boot(&self) -> bool {
        self.validate_on_boot
    }

    /// Builds a JSON snapshot of the framework [`Config`] plus any registered typed sections.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError::Serialization`] if a registered typed section fails
    /// to serialize.
    pub fn snapshot(&self, config: &Config) -> Result<Value, ConfigValidatorError> {
        let mut root = Map::new();

        root.insert(
            "app".to_owned(),
            json!({
                "name": config.app.name,
                "env": config.app.env.as_str(),
                "debug": config.app.debug,
                "url": config.app.url,
                "key": config.app.key.as_deref(),
            }),
        );

        for (section, extractor) in &self.extractors {
            root.insert(section.clone(), extractor(config)?);
        }

        for (section, value) in &self.extra_values {
            root.insert(section.clone(), value.clone());
        }

        Ok(Value::Object(root))
    }

    fn snapshot_for<S: AsRef<str>>(
        &self,
        config: &Config,
        sections: &[S],
    ) -> Result<Value, ConfigValidatorError> {
        let mut root = Map::new();
        let include = |name: &str| sections.is_empty() || sections.iter().any(|s| s.as_ref() == name);

        if include("app") {
            root.insert(
                "app".to_owned(),
                json!({
                    "name": config.app.name,
                    "env": config.app.env.as_str(),
                    "debug": config.app.debug,
                    "url": config.app.url,
                    "key": config.app.key.as_deref(),
                }),
            );
        }

        for (section, extractor) in &self.extractors {
            if include(section) {
                root.insert(section.clone(), extractor(config)?);
            }
        }

        for (section, value) in &self.extra_values {
            if include(section) {
                root.insert(section.clone(), value.clone());
            }
        }

        Ok(Value::Object(root))
    }

    /// Validates `config` using all registered rulesets (or only `sections` when non-empty).
    ///
    /// When `environment_override` is `Some`, it overrides `config.app.env`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError`] if serialization fails, no matching rulesets exist,
    /// or validation fails.
    pub fn validate<S: AsRef<str>>(
        &self,
        config: &Config,
        sections: &[S],
        environment_override: Option<&str>,
    ) -> Result<(), ConfigValidatorError> {
        let snapshot = self.snapshot_for(config, sections)?;
        let env = environment_override.unwrap_or_else(|| config.app.env.as_str());

        let mut validator = ConfigValidator::new(env);
        validator.register_rulesets(self.rulesets.clone());
        validator.run(&snapshot, sections).map(|_| ())
    }

    /// Validates `config` and returns `(passed, formatted_report)` without throwing on
    /// validation failures.
    ///
    /// The returned report never contains raw config values.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError`] if serialization fails or no matching rulesets exist.
    pub fn validate_report<S: AsRef<str>>(
        &self,
        config: &Config,
        sections: &[S],
        environment_override: Option<&str>,
    ) -> Result<(bool, String), ConfigValidatorError> {
        let snapshot = self.snapshot_for(config, sections)?;
        let env = environment_override.unwrap_or_else(|| config.app.env.as_str());

        let mut validator = ConfigValidator::new(env);
        validator.throw_on_failure(false);
        validator.register_rulesets(self.rulesets.clone());
        let passed = validator.run(&snapshot, sections)?;
        let report = format_validation_report(validator.errors());
        Ok((passed, report))
    }
}
