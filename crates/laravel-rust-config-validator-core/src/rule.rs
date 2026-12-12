//! Configuration validation rule builders and built-in rules.
//!
//! PHP: `AshAllenDesign\ConfigValidator\Services\Rule`.

use std::collections::BTreeMap;
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;

use serde_json::Value;

use crate::error::ConfigValidatorError;

/// Production environment name (`"production"`).
///
/// PHP: `Rule::ENV_PRODUCTION`.
pub const ENV_PRODUCTION: &str = "production";

/// Local environment name (`"local"`).
///
/// PHP: `Rule::ENV_LOCAL`.
pub const ENV_LOCAL: &str = "local";

/// Testing environment name (`"testing"`).
///
/// PHP: `Rule::ENV_TESTING`.
pub const ENV_TESTING: &str = "testing";

/// Custom validation closure taking `(attribute_key, optional_value)` and returning
/// `Ok(())` on pass or `Err(message)` on failure.
///
/// Custom closures should never include raw config values in returned error messages.
pub type CustomRuleFn = Arc<dyn Fn(&str, Option<&Value>) -> Result<(), String> + Send + Sync>;

/// A single validation rule applied to a configuration field.
#[derive(Clone)]
#[non_exhaustive]
pub enum ValidationRule {
    /// Field must be present and non-empty (`required`).
    Required,
    /// Field may be `null` or missing; when `null`, subsequent rules are skipped (`nullable`).
    Nullable,
    /// Field must be a JSON string (`string`).
    String,
    /// Field must be a boolean or boolean-like value (`boolean`).
    Boolean,
    /// Field must be an integer (`integer`).
    Integer,
    /// Field must be a number (`numeric`).
    Numeric,
    /// Field must be an array or object (`array`).
    Array,
    /// Field must be a valid URL (`url`).
    Url,
    /// Field must be a valid email address (`email`).
    Email,
    /// Field string representation must be one of the allowed values (`in:a,b,...`).
    In(Vec<String>),
    /// Field string representation must not be one of the disallowed values (`not_in:a,b,...`).
    NotIn(Vec<String>),
    /// Minimum numeric value, string character length, or array length (`min:n`).
    Min(f64),
    /// Maximum numeric value, string character length, or array length (`max:n`).
    Max(f64),
    /// Inclusive range for numeric value, string character length, or array length (`between:min,max`).
    Between(f64, f64),
    /// Exact numeric value, string character length, or array length (`size:n`).
    Size(f64),
    /// String must start with one of the prefixes (`starts_with:a,b,...`).
    StartsWith(Vec<String>),
    /// String must end with one of the suffixes (`ends_with:a,b,...`).
    EndsWith(Vec<String>),
    /// Field must be a valid IANA timezone name or `UTC` (`timezone`).
    Timezone,
    /// Field must be a valid IPv4 or IPv6 address (`ip`).
    Ip,
    /// Field must be a valid IPv4 address (`ipv4`).
    Ipv4,
    /// Field must be a valid IPv6 address (`ipv6`).
    Ipv6,
    /// Field must be a valid JSON string (`json`).
    Json,
    /// Field must be a valid UUID string (`uuid`).
    Uuid,
    /// Field must contain only ASCII alphabetic characters (`alpha`).
    Alpha,
    /// Field must contain only ASCII alphanumeric characters (`alpha_num`).
    AlphaNum,
    /// Field must contain only ASCII alphanumeric characters, dashes, or underscores (`alpha_dash`).
    AlphaDash,
    /// Field key must be present in the config map, even if `null` or empty (`present`).
    Present,
    /// When present, the field must not be empty (`filled`).
    Filled,
    /// Field must be `"yes"`, `"on"`, `1`, `"1"`, `true`, or `"true"` (`accepted`).
    Accepted,
    /// Field must be missing or empty (`prohibited`).
    Prohibited,
    /// Custom validation closure.
    Custom {
        /// Rule key used for custom message lookup (e.g. `"custom"`).
        name: String,
        /// Validation predicate.
        func: CustomRuleFn,
    },
}

impl fmt::Debug for ValidationRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Custom { name, .. } => f.debug_struct("Custom").field("name", name).finish(),
            other => write!(f, "{}", other.rule_name()),
        }
    }
}

impl ValidationRule {
    /// Creates a custom validation rule from a closure.
    pub fn custom<F>(name: impl Into<String>, func: F) -> Self
    where
        F: Fn(&str, Option<&Value>) -> Result<(), String> + Send + Sync + 'static,
    {
        Self::Custom {
            name: name.into(),
            func: Arc::new(func),
        }
    }

    /// Parses a Laravel-style rule string such as `"required"`, `"in:local,production"`,
    /// or `"between:1,65535"`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError::InvalidRuleSpec`] if the rule name is unknown or
    /// its parameters cannot be parsed.
    pub fn parse(spec: &str) -> Result<Self, ConfigValidatorError> {
        let trimmed = spec.trim();
        let (name, args) = match trimmed.split_once(':') {
            Some((n, a)) => (n.trim(), Some(a)),
            None => (trimmed, None),
        };

        match name {
            "required" => Ok(Self::Required),
            "nullable" => Ok(Self::Nullable),
            "string" => Ok(Self::String),
            "boolean" | "bool" => Ok(Self::Boolean),
            "integer" | "int" => Ok(Self::Integer),
            "numeric" => Ok(Self::Numeric),
            "array" => Ok(Self::Array),
            "url" => Ok(Self::Url),
            "email" => Ok(Self::Email),
            "timezone" => Ok(Self::Timezone),
            "ip" => Ok(Self::Ip),
            "ipv4" => Ok(Self::Ipv4),
            "ipv6" => Ok(Self::Ipv6),
            "json" => Ok(Self::Json),
            "uuid" => Ok(Self::Uuid),
            "alpha" => Ok(Self::Alpha),
            "alpha_num" => Ok(Self::AlphaNum),
            "alpha_dash" => Ok(Self::AlphaDash),
            "present" => Ok(Self::Present),
            "filled" => Ok(Self::Filled),
            "accepted" => Ok(Self::Accepted),
            "prohibited" => Ok(Self::Prohibited),
            "in" => Ok(Self::In(parse_list(trimmed, args)?)),
            "not_in" => Ok(Self::NotIn(parse_list(trimmed, args)?)),
            "starts_with" => Ok(Self::StartsWith(parse_list(trimmed, args)?)),
            "ends_with" => Ok(Self::EndsWith(parse_list(trimmed, args)?)),
            "min" => Ok(Self::Min(parse_f64(trimmed, args)?)),
            "max" => Ok(Self::Max(parse_f64(trimmed, args)?)),
            "size" => Ok(Self::Size(parse_f64(trimmed, args)?)),
            "between" => {
                let parts = parse_list(trimmed, args)?;
                if parts.len() != 2 {
                    return Err(ConfigValidatorError::InvalidRuleSpec {
                        rule: trimmed.to_owned(),
                        reason: "between requires exactly two numeric bounds".to_owned(),
                    });
                }
                let lo = parse_f64(trimmed, Some(&parts[0]))?;
                let hi = parse_f64(trimmed, Some(&parts[1]))?;
                Ok(Self::Between(lo, hi))
            }
            _ => Err(ConfigValidatorError::InvalidRuleSpec {
                rule: trimmed.to_owned(),
                reason: format!("unsupported rule `{name}`"),
            }),
        }
    }

    /// Returns the canonical Laravel rule name used for custom message lookup.
    #[must_use]
    pub fn rule_name(&self) -> &str {
        match self {
            Self::Required => "required",
            Self::Nullable => "nullable",
            Self::String => "string",
            Self::Boolean => "boolean",
            Self::Integer => "integer",
            Self::Numeric => "numeric",
            Self::Array => "array",
            Self::Url => "url",
            Self::Email => "email",
            Self::In(_) => "in",
            Self::NotIn(_) => "not_in",
            Self::Min(_) => "min",
            Self::Max(_) => "max",
            Self::Between(_, _) => "between",
            Self::Size(_) => "size",
            Self::StartsWith(_) => "starts_with",
            Self::EndsWith(_) => "ends_with",
            Self::Timezone => "timezone",
            Self::Ip => "ip",
            Self::Ipv4 => "ipv4",
            Self::Ipv6 => "ipv6",
            Self::Json => "json",
            Self::Uuid => "uuid",
            Self::Alpha => "alpha",
            Self::AlphaNum => "alpha_num",
            Self::AlphaDash => "alpha_dash",
            Self::Present => "present",
            Self::Filled => "filled",
            Self::Accepted => "accepted",
            Self::Prohibited => "prohibited",
            Self::Custom { name, .. } => name.as_str(),
        }
    }

    /// Evaluates this rule against a field value.
    ///
    /// Returns `Ok(())` when the value passes, or `Err(default_message)` when it fails.
    /// Never includes the raw value in the returned error message.
    pub(crate) fn evaluate(
        &self,
        attribute: &str,
        present: bool,
        value: Option<&Value>,
        is_numeric_field: bool,
    ) -> Result<(), String> {
        match self {
            Self::Nullable => Ok(()),
            Self::Required => {
                if is_empty_value(value) {
                    Err(format!("The {attribute} field is required."))
                } else {
                    Ok(())
                }
            }
            Self::Present => {
                if present {
                    Ok(())
                } else {
                    Err(format!("The {attribute} field must be present."))
                }
            }
            Self::Filled => {
                if present && is_empty_value(value) {
                    Err(format!("The {attribute} field must have a value."))
                } else {
                    Ok(())
                }
            }
            Self::Prohibited => {
                if !is_empty_value(value) {
                    Err(format!("The {attribute} field is prohibited."))
                } else {
                    Ok(())
                }
            }
            Self::String => match value {
                Some(Value::String(_)) => Ok(()),
                _ => Err(format!("The {attribute} field must be a string.")),
            },
            Self::Boolean => match value {
                Some(Value::Bool(_)) => Ok(()),
                Some(Value::Number(n)) if n.as_i64() == Some(0) || n.as_i64() == Some(1) => Ok(()),
                Some(Value::String(s)) if matches!(s.as_str(), "0" | "1") => Ok(()),
                _ => Err(format!("The {attribute} field must be true or false.")),
            },
            Self::Integer => match value {
                Some(Value::Number(n)) if n.is_i64() || n.is_u64() => Ok(()),
                Some(Value::String(s)) if s.parse::<i64>().is_ok() => Ok(()),
                _ => Err(format!("The {attribute} field must be an integer.")),
            },
            Self::Numeric => match value {
                Some(Value::Number(n)) if n.as_f64().is_some_and(f64::is_finite) => Ok(()),
                Some(Value::String(s)) if s.trim().parse::<f64>().is_ok_and(f64::is_finite) => Ok(()),
                _ => Err(format!("The {attribute} field must be a number.")),
            },
            Self::Array => match value {
                Some(Value::Array(_) | Value::Object(_)) => Ok(()),
                _ => Err(format!("The {attribute} field must be an array.")),
            },
            Self::Url => match value {
                Some(Value::String(s)) if is_valid_url(s) => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid URL.")),
            },
            Self::Email => match value {
                Some(Value::String(s)) if is_valid_email(s) => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid email address.")),
            },
            Self::In(allowed) => {
                if value_as_string(value).is_some_and(|s| allowed.iter().any(|a| a == &s)) {
                    Ok(())
                } else {
                    Err(format!("The selected {attribute} is invalid."))
                }
            }
            Self::NotIn(disallowed) => {
                if value_as_string(value).is_some_and(|s| disallowed.iter().any(|d| d == &s)) {
                    Err(format!("The selected {attribute} is invalid."))
                } else {
                    Ok(())
                }
            }
            Self::Min(min) => {
                let Some(size) = measure_value(value, is_numeric_field).filter(|v| v.is_finite()) else {
                    return Err(format!(
                        "The {attribute} field must be at least {}.",
                        fmt_num(*min)
                    ));
                };
                if !min.is_finite() || size < *min {
                    Err(match value {
                        Some(Value::String(_)) if !is_numeric_field => format!(
                            "The {attribute} field must be at least {} characters.",
                            fmt_num(*min)
                        ),
                        Some(Value::Array(_) | Value::Object(_)) => format!(
                            "The {attribute} field must have at least {} items.",
                            fmt_num(*min)
                        ),
                        _ => format!("The {attribute} field must be at least {}.", fmt_num(*min)),
                    })
                } else {
                    Ok(())
                }
            }
            Self::Max(max) => {
                let Some(size) = measure_value(value, is_numeric_field).filter(|v| v.is_finite()) else {
                    return Err(format!(
                        "The {attribute} field must not be greater than {}.",
                        fmt_num(*max)
                    ));
                };
                if !max.is_finite() || size > *max {
                    Err(match value {
                        Some(Value::String(_)) if !is_numeric_field => format!(
                            "The {attribute} field must not be greater than {} characters.",
                            fmt_num(*max)
                        ),
                        Some(Value::Array(_) | Value::Object(_)) => format!(
                            "The {attribute} field must not have more than {} items.",
                            fmt_num(*max)
                        ),
                        _ => format!(
                            "The {attribute} field must not be greater than {}.",
                            fmt_num(*max)
                        ),
                    })
                } else {
                    Ok(())
                }
            }
            Self::Between(lo, hi) => {
                let Some(size) = measure_value(value, is_numeric_field).filter(|v| v.is_finite()) else {
                    return Err(format!(
                        "The {attribute} field must be between {} and {}.",
                        fmt_num(*lo),
                        fmt_num(*hi)
                    ));
                };
                if !lo.is_finite() || !hi.is_finite() || size < *lo || size > *hi {
                    Err(match value {
                        Some(Value::String(_)) if !is_numeric_field => format!(
                            "The {attribute} field must be between {} and {} characters.",
                            fmt_num(*lo),
                            fmt_num(*hi)
                        ),
                        Some(Value::Array(_) | Value::Object(_)) => format!(
                            "The {attribute} field must have between {} and {} items.",
                            fmt_num(*lo),
                            fmt_num(*hi)
                        ),
                        _ => format!(
                            "The {attribute} field must be between {} and {}.",
                            fmt_num(*lo),
                            fmt_num(*hi)
                        ),
                    })
                } else {
                    Ok(())
                }
            }
            Self::Size(expected) => {
                let Some(size) = measure_value(value, is_numeric_field).filter(|v| v.is_finite()) else {
                    return Err(format!("The {attribute} field must be {}.", fmt_num(*expected)));
                };
                if !expected.is_finite() || (size - *expected).abs() > f64::EPSILON {
                    Err(match value {
                        Some(Value::String(_)) if !is_numeric_field => {
                            format!("The {attribute} field must be {} characters.", fmt_num(*expected))
                        }
                        Some(Value::Array(_) | Value::Object(_)) => {
                            format!("The {attribute} field must contain {} items.", fmt_num(*expected))
                        }
                        _ => format!("The {attribute} field must be {}.", fmt_num(*expected)),
                    })
                } else {
                    Ok(())
                }
            }
            Self::StartsWith(prefixes) => match value {
                Some(Value::String(s)) if prefixes.iter().any(|p| s.starts_with(p.as_str())) => Ok(()),
                _ => Err(format!(
                    "The {attribute} field must start with one of the following: {}.",
                    prefixes.join(", ")
                )),
            },
            Self::EndsWith(suffixes) => match value {
                Some(Value::String(s)) if suffixes.iter().any(|p| s.ends_with(p.as_str())) => Ok(()),
                _ => Err(format!(
                    "The {attribute} field must end with one of the following: {}.",
                    suffixes.join(", ")
                )),
            },
            Self::Timezone => match value {
                Some(Value::String(s)) if is_valid_timezone(s) => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid timezone.")),
            },
            Self::Ip => match value {
                Some(Value::String(s)) if s.parse::<IpAddr>().is_ok() => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid IP address.")),
            },
            Self::Ipv4 => match value {
                Some(Value::String(s)) if s.parse::<Ipv4Addr>().is_ok() => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid IPv4 address.")),
            },
            Self::Ipv6 => match value {
                Some(Value::String(s)) if s.parse::<Ipv6Addr>().is_ok() => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid IPv6 address.")),
            },
            Self::Json => match value {
                Some(Value::String(s)) if serde_json::from_str::<Value>(s).is_ok() => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid JSON string.")),
            },
            Self::Uuid => match value {
                Some(Value::String(s)) if is_valid_uuid(s) => Ok(()),
                _ => Err(format!("The {attribute} field must be a valid UUID.")),
            },
            Self::Alpha => match value {
                Some(Value::String(s)) if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic()) => {
                    Ok(())
                }
                _ => Err(format!("The {attribute} field must only contain letters.")),
            },
            Self::AlphaNum => match value {
                Some(Value::String(s)) if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric()) => {
                    Ok(())
                }
                _ => Err(format!(
                    "The {attribute} field must only contain letters and numbers."
                )),
            },
            Self::AlphaDash => match value {
                Some(Value::String(s))
                    if !s.is_empty()
                        && s.chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') =>
                {
                    Ok(())
                }
                _ => Err(format!(
                    "The {attribute} field must only contain letters, numbers, dashes, and underscores."
                )),
            },
            Self::Accepted => {
                let accepted = match value {
                    Some(Value::Bool(true)) => true,
                    Some(Value::Number(n)) => n.as_i64() == Some(1),
                    Some(Value::String(s)) => {
                        matches!(s.as_str(), "yes" | "on" | "1" | "true")
                    }
                    _ => false,
                };
                if accepted {
                    Ok(())
                } else {
                    Err(format!("The {attribute} field must be accepted."))
                }
            }
            Self::Custom { func, .. } => func(attribute, value).map_err(|msg| {
                if value.is_some_and(|v| contains_any_leaf_value(v, &msg)) {
                    format!("The {attribute} field failed validation.")
                } else {
                    msg
                }
            }),
        }
    }
}

/// Builder for a configuration field's validation rules, custom messages, and environments.
///
/// PHP: `AshAllenDesign\ConfigValidator\Services\Rule`.
///
/// ```
/// use laravel_rust_config_validator_core::{Rule, ValidationRule, ENV_PRODUCTION};
///
/// let rule = Rule::make("url")
///     .rules([ValidationRule::Required, ValidationRule::Url])
///     .messages([("required", "APP_URL must be set.")])
///     .environments([ENV_PRODUCTION]);
///
/// assert_eq!(rule.field_name(), "url");
/// assert_eq!(rule.get_environments(), &["production"]);
/// ```
#[derive(Debug, Clone)]
pub struct Rule {
    field_name: String,
    rules: Vec<ValidationRule>,
    messages: BTreeMap<String, String>,
    environments: Vec<String>,
}

impl Rule {
    /// Creates a new [`Rule`] for `field_name`.
    ///
    /// PHP: `Rule::make($fieldName)`.
    #[must_use]
    pub fn make(field_name: impl Into<String>) -> Self {
        Self {
            field_name: field_name.into(),
            rules: Vec::new(),
            messages: BTreeMap::new(),
            environments: Vec::new(),
        }
    }

    /// Appends validation rules to this field (merges with previously added rules).
    ///
    /// PHP: `Rule::rules(array $rules)`.
    #[must_use]
    pub fn rules(mut self, rules: impl IntoIterator<Item = ValidationRule>) -> Self {
        self.rules.extend(rules);
        self
    }

    /// Appends Laravel-style string validation rules (e.g. `["required", "url"]`).
    ///
    /// # Errors
    ///
    /// Returns [`ConfigValidatorError::InvalidRuleSpec`] if any rule string is invalid.
    pub fn rule_strings<I, S>(mut self, rules: I) -> Result<Self, ConfigValidatorError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for spec in rules {
            self.rules.push(ValidationRule::parse(spec.as_ref())?);
        }
        Ok(self)
    }

    /// Appends a custom closure validation rule.
    ///
    /// PHP: passing a `Closure` in `Rule::rules([...])`.
    #[must_use]
    pub fn custom<F>(mut self, name: impl Into<String>, func: F) -> Self
    where
        F: Fn(&str, Option<&Value>) -> Result<(), String> + Send + Sync + 'static,
    {
        self.rules.push(ValidationRule::custom(name, func));
        self
    }

    /// Appends custom error messages keyed by rule name (merges with previously added messages).
    ///
    /// PHP: `Rule::messages(array $messages)`.
    #[must_use]
    pub fn messages<I, K, V>(mut self, messages: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        for (k, v) in messages {
            self.messages.insert(k.into(), v.into());
        }
        self
    }

    /// Restricts this rule to the named environments (merges with previously added environments).
    ///
    /// An empty environment list means the rule runs in all environments.
    ///
    /// PHP: `Rule::environments(array $environments)`.
    #[must_use]
    pub fn environments<I, S>(mut self, environments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.environments.extend(environments.into_iter().map(Into::into));
        self
    }

    /// Returns the config field name (relative to its section).
    ///
    /// PHP: `Rule::getFieldName()`.
    #[must_use]
    pub fn field_name(&self) -> &str {
        &self.field_name
    }

    /// Returns the validation rules attached to this field.
    ///
    /// PHP: `Rule::getRules()`.
    #[must_use]
    pub fn get_rules(&self) -> &[ValidationRule] {
        &self.rules
    }

    /// Returns the custom error messages attached to this field.
    ///
    /// PHP: `Rule::getMessages()`.
    #[must_use]
    pub fn get_messages(&self) -> &BTreeMap<String, String> {
        &self.messages
    }

    /// Returns the environments this rule applies to (empty means all environments).
    ///
    /// PHP: `Rule::getEnvironments()`.
    #[must_use]
    pub fn get_environments(&self) -> &[String] {
        &self.environments
    }
}

fn parse_list(rule: &str, args: Option<&str>) -> Result<Vec<String>, ConfigValidatorError> {
    let Some(raw) = args else {
        return Err(ConfigValidatorError::InvalidRuleSpec {
            rule: rule.to_owned(),
            reason: "missing argument list".to_owned(),
        });
    };
    let items: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    if items.is_empty() {
        return Err(ConfigValidatorError::InvalidRuleSpec {
            rule: rule.to_owned(),
            reason: "argument list must not be empty".to_owned(),
        });
    }
    Ok(items)
}

fn parse_f64(rule: &str, args: Option<&str>) -> Result<f64, ConfigValidatorError> {
    let Some(raw) = args else {
        return Err(ConfigValidatorError::InvalidRuleSpec {
            rule: rule.to_owned(),
            reason: "missing numeric argument".to_owned(),
        });
    };
    let val = raw
        .trim()
        .parse::<f64>()
        .map_err(|_| ConfigValidatorError::InvalidRuleSpec {
            rule: rule.to_owned(),
            reason: "invalid numeric argument".to_owned(),
        })?;
    if !val.is_finite() {
        return Err(ConfigValidatorError::InvalidRuleSpec {
            rule: rule.to_owned(),
            reason: "numeric argument must be finite".to_owned(),
        });
    }
    Ok(val)
}

pub(crate) fn is_empty_value(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        Some(Value::Object(o)) => o.is_empty(),
        _ => false,
    }
}

fn value_as_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn measure_value(value: Option<&Value>, is_numeric_field: bool) -> Option<f64> {
    match value? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => {
            if is_numeric_field {
                s.trim().parse::<f64>().ok()
            } else {
                Some(s.chars().count() as f64)
            }
        }
        Value::Array(a) => Some(a.len() as f64),
        Value::Object(o) => Some(o.len() as f64),
        _ => None,
    }
}

fn fmt_num(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{n:.0}")
    } else {
        format!("{n}")
    }
}

fn is_valid_url(s: &str) -> bool {
    match url::Url::parse(s) {
        Ok(u) => matches!(u.scheme(), "http" | "https" | "ftp" | "ftps") && u.has_host(),
        Err(_) => false,
    }
}

fn is_valid_email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !local.contains(char::is_whitespace)
        && !domain.contains(char::is_whitespace)
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

fn is_valid_timezone(s: &str) -> bool {
    if s == "UTC" || s == "GMT" {
        return true;
    }
    let Some((region, city)) = s.split_once('/') else {
        return false;
    };
    matches!(
        region,
        "Africa"
            | "America"
            | "Antarctica"
            | "Arctic"
            | "Asia"
            | "Atlantic"
            | "Australia"
            | "Europe"
            | "Indian"
            | "Pacific"
            | "Etc"
    ) && !city.is_empty()
        && city
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '/'))
}

fn is_valid_uuid(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (i, &b) in bytes.iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

fn contains_any_leaf_value(value: &Value, haystack: &str) -> bool {
    match value {
        Value::String(s) => !s.is_empty() && haystack.contains(s.as_str()),
        Value::Number(n) => haystack.contains(&n.to_string()),
        Value::Array(items) => items.iter().any(|item| contains_any_leaf_value(item, haystack)),
        Value::Object(map) => map.values().any(|val| contains_any_leaf_value(val, haystack)),
        Value::Bool(b) => haystack.contains(&b.to_string()),
        Value::Null => haystack.contains("null"),
    }
}
