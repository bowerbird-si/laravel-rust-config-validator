//! Configuration validation runner and report formatter.
//!
//! PHP: `AshAllenDesign\ConfigValidator\Services\ConfigValidator` and
//! `AshAllenDesign\ConfigValidator\Services\ValidationRepository`.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::error::ConfigValidatorError;
use crate::rule::{Rule, ValidationRule, is_empty_value};

/// Validates application configuration against registered or inline [`Rule`] sets.
///
/// PHP: `AshAllenDesign\ConfigValidator\Services\ConfigValidator`.
///
/// ```
/// use laravel_rust_config_validator_core::{ConfigValidator, Rule, ValidationRule};
/// use serde_json::json;
///
/// let config = json!({
///     "app": {
///         "name": "Example App",
///         "url": "https://example.com"
///     }
/// });
///
/// let mut validator = ConfigValidator::new("production");
/// let passed = validator
///     .run_inline(
///         &config,
///         [(
///             "app",
///             vec![
///                 Rule::make("name").rules([ValidationRule::Required, ValidationRule::String]),
///                 Rule::make("url").rules([ValidationRule::Required, ValidationRule::Url]),
///             ],
///         )],
///     )
///     .expect("valid config");
///
/// assert!(passed);
/// assert!(validator.errors().is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct ConfigValidator {
    environment: String,
    throw_on_failure: bool,
    rulesets: BTreeMap<String, Vec<Rule>>,
    errors: BTreeMap<String, Vec<String>>,
}

impl Default for ConfigValidator {
    fn default() -> Self {
        Self::new("production")
    }
}

impl ConfigValidator {
    /// Creates a new validator for the given application `environment` (e.g. `"production"`).
    #[must_use]
    pub fn new(environment: impl Into<String>) -> Self {
        Self {
            environment: environment.into(),
            throw_on_failure: true,
            rulesets: BTreeMap::new(),
            errors: BTreeMap::new(),
        }
    }

    /// Sets the environment used to filter environment-scoped rules.
    pub fn set_environment(&mut self, environment: impl Into<String>) -> &mut Self {
        self.environment = environment.into();
        self
    }

    /// Returns the active environment name.
    #[must_use]
    pub fn environment(&self) -> &str {
        &self.environment
    }

    /// Controls whether validation failure returns `Err(ConfigValidatorError::InvalidConfigValue)`
    /// (`true`, the default) or returns `Ok(false)` while populating [`Self::errors`].
    ///
    /// PHP: `ConfigValidator::throwExceptionOnFailure(bool $throwException = true)`.
    pub fn throw_on_failure(&mut self, throw: bool) -> &mut Self {
        self.throw_on_failure = throw;
        self
    }

    /// Registers a ruleset for a configuration section (e.g. `"app"`, `"mail"`).
    pub fn register_ruleset(&mut self, section: impl Into<String>, rules: Vec<Rule>) -> &mut Self {
        self.rulesets.insert(section.into(), rules);
        self
    }

    /// Registers multiple rulesets keyed by section name.
    pub fn register_rulesets<I, K>(&mut self, rulesets: I) -> &mut Self
    where
        I: IntoIterator<Item = (K, Vec<Rule>)>,
        K: Into<String>,
    {
        for (section, rules) in rulesets {
            self.rulesets.insert(section.into(), rules);
        }
        self
    }

    /// Returns the registered rulesets keyed by section name.
    #[must_use]
    pub fn rulesets(&self) -> &BTreeMap<String, Vec<Rule>> {
        &self.rulesets
    }

    /// Returns validation errors from the most recent run, keyed by dotted config key.
    ///
    /// PHP: `ConfigValidator::errors()`.
    #[must_use]
    pub fn errors(&self) -> &BTreeMap<String, Vec<String>> {
        &self.errors
    }

    /// Validates `config` against registered rulesets, optionally filtered to `sections`.
    ///
    /// When `sections` is empty, all registered rulesets are validated.
    ///
    /// PHP: `ConfigValidator::run(array $configFiles = [], ?string $validationFolderPath = null)`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError::NoRulesetsFound`] when no rulesets are registered,
    /// [`ConfigValidatorError::UnknownSection`] when a requested section is not registered,
    /// or [`ConfigValidatorError::InvalidConfigValue`] when validation fails and
    /// `throw_on_failure` is `true`.
    pub fn run<S: AsRef<str>>(
        &mut self,
        config: &Value,
        sections: &[S],
    ) -> Result<bool, ConfigValidatorError> {
        self.errors.clear();
        if self.rulesets.is_empty() {
            return Err(ConfigValidatorError::NoRulesetsFound);
        }

        let selected: Vec<(String, Vec<Rule>)> = if sections.is_empty() {
            self.rulesets
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        } else {
            let mut out = Vec::with_capacity(sections.len());
            for section in sections {
                let key = section.as_ref();
                let Some(rules) = self.rulesets.get(key) else {
                    return Err(ConfigValidatorError::UnknownSection {
                        section: key.to_owned(),
                    });
                };
                out.push((key.to_owned(), rules.clone()));
            }
            out
        };

        self.evaluate_groups(config, &selected)
    }

    /// Validates `config` against inline `rule_groups` keyed by section name.
    ///
    /// PHP: `ConfigValidator::runInline(array $ruleGroups)`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError::InvalidConfigValue`] when validation fails and
    /// `throw_on_failure` is `true`.
    pub fn run_inline<I, K>(&mut self, config: &Value, rule_groups: I) -> Result<bool, ConfigValidatorError>
    where
        I: IntoIterator<Item = (K, Vec<Rule>)>,
        K: Into<String>,
    {
        let groups: Vec<(String, Vec<Rule>)> = rule_groups.into_iter().map(|(k, v)| (k.into(), v)).collect();
        self.evaluate_groups(config, &groups)
    }

    /// Validates a typed Rust configuration struct serialized under `section`.
    ///
    /// This provides a Rust-native way to validate strongly-typed config sections at startup
    /// without manually constructing a `serde_json::Value` tree.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError::Serialization`] if `config` fails to serialize, or
    /// [`ConfigValidatorError::InvalidConfigValue`] if validation fails and `throw_on_failure`
    /// is `true`.
    pub fn validate_typed_config<T: Serialize>(
        &mut self,
        section: &str,
        config: &T,
        rules: Vec<Rule>,
    ) -> Result<bool, ConfigValidatorError> {
        let section_value =
            serde_json::to_value(config).map_err(|_| ConfigValidatorError::Serialization {
                section: section.to_owned(),
            })?;
        let mut root = Map::new();
        root.insert(section.to_owned(), section_value);
        self.run_inline(&Value::Object(root), [(section, rules)])
    }

    fn evaluate_groups(
        &mut self,
        config: &Value,
        groups: &[(String, Vec<Rule>)],
    ) -> Result<bool, ConfigValidatorError> {
        self.errors.clear();
        let mut first_error: Option<String> = None;

        for (section, rules) in groups {
            for rule in rules {
                if !self.should_validate(rule) {
                    continue;
                }

                let full_key = format!("{section}.{}", rule.field_name());
                let (present, value) = lookup_dotted(config, &full_key);

                let is_nullable = rule
                    .get_rules()
                    .iter()
                    .any(|r| matches!(r, ValidationRule::Nullable));
                let is_numeric_field = rule
                    .get_rules()
                    .iter()
                    .any(|r| matches!(r, ValidationRule::Integer | ValidationRule::Numeric));

                let mut field_errors = Vec::new();
                for check in rule.get_rules() {
                    if matches!(check, ValidationRule::Nullable) {
                        continue;
                    }
                    if is_nullable
                        && matches!(value, None | Some(Value::Null))
                        && !matches!(
                            check,
                            ValidationRule::Required | ValidationRule::Present | ValidationRule::Prohibited
                        )
                    {
                        continue;
                    }
                    // Match Laravel's implicit-vs-explicit rule semantics: non-implicit rules
                    // are skipped when the value is empty (null/empty string) unless Required
                    // already failed.
                    let is_implicit = matches!(
                        check,
                        ValidationRule::Required
                            | ValidationRule::Present
                            | ValidationRule::Filled
                            | ValidationRule::Prohibited
                            | ValidationRule::Accepted
                            | ValidationRule::Custom { .. }
                    );
                    if !is_implicit && is_empty_value(value) {
                        continue;
                    }

                    if let Err(default_msg) = check.evaluate(&full_key, present, value, is_numeric_field) {
                        let msg = rule
                            .get_messages()
                            .get(check.rule_name())
                            .map(|custom| custom.replace(":attribute", &full_key))
                            .unwrap_or(default_msg);
                        if first_error.is_none() {
                            first_error = Some(msg.clone());
                        }
                        field_errors.push(msg);
                    }
                }

                if !field_errors.is_empty() {
                    self.errors.insert(full_key, field_errors);
                }
            }
        }

        if let Some(first_message) = first_error {
            if self.throw_on_failure {
                return Err(ConfigValidatorError::InvalidConfigValue {
                    first_message,
                    errors: self.errors.clone(),
                });
            }
            return Ok(false);
        }

        Ok(true)
    }

    fn should_validate(&self, rule: &Rule) -> bool {
        let envs = rule.get_environments();
        envs.is_empty() || envs.iter().any(|e| e == &self.environment)
    }
}

/// Formats validation errors for console output without ever printing raw config values.
///
/// Security: unlike PHP's `validate-config.blade.php` view, this formatter intentionally
/// omits raw config values so secrets (app keys, database passwords, API tokens) are never
/// written to terminal logs or CI output.
#[must_use]
pub fn format_validation_report(errors: &BTreeMap<String, Vec<String>>) -> String {
    if errors.is_empty() {
        return "Config validation passed!".to_owned();
    }

    let mut out = String::from("Config validation failed!\n\n");
    out.push_str(&format!("{} errors found in your application:\n", errors.len()));

    for (key, messages) in errors {
        out.push_str(&format!("\n{key}\n"));
        for msg in messages {
            out.push_str(&format!("  - {msg}\n"));
        }
    }

    out
}

/// Looks up a dotted path (e.g. `app.maintenance.driver`) in a JSON value tree.
///
/// Supports both nested objects (`{"app": {"maintenance": {"driver": "file"}}}`) and
/// flat dotted keys (`{"app.maintenance.driver": "file"}`).
fn lookup_dotted<'a>(root: &'a Value, path: &str) -> (bool, Option<&'a Value>) {
    if let Value::Object(map) = root
        && let Some(val) = map.get(path)
    {
        return (true, Some(val));
    }

    let mut current = root;
    for segment in path.split('.') {
        match current {
            Value::Object(map) => {
                let Some(next) = map.get(segment) else {
                    return (false, None);
                };
                current = next;
            }
            Value::Array(items) => {
                let Ok(idx) = segment.parse::<usize>() else {
                    return (false, None);
                };
                let Some(next) = items.get(idx) else {
                    return (false, None);
                };
                current = next;
            }
            _ => return (false, None),
        }
    }

    (true, Some(current))
}
