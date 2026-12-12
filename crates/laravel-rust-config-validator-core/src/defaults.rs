//! Built-in default ruleset builders for standard Laravel configuration sections.
//!
//! PHP: `stubs/config-validation/laravel-*/` published by `ConfigValidatorProvider`.

use std::collections::BTreeMap;

use crate::rule::{ENV_PRODUCTION, Rule, ValidationRule};

/// Returns default validation rules for the `app` configuration section.
#[must_use]
pub fn app() -> Vec<Rule> {
    vec![
        Rule::make("name").rules([ValidationRule::Required, ValidationRule::String]),
        Rule::make("env").rules([ValidationRule::Required, ValidationRule::String]),
        Rule::make("debug").rules([ValidationRule::Boolean]),
        Rule::make("url").rules([ValidationRule::Url]),
        Rule::make("asset_url").rules([ValidationRule::Nullable, ValidationRule::Url]),
        Rule::make("timezone").rules([ValidationRule::Timezone]),
        Rule::make("locale").rules([ValidationRule::String]),
        Rule::make("fallback_locale").rules([ValidationRule::String]),
        Rule::make("cipher").rules([ValidationRule::String]),
        Rule::make("key")
            .rules([ValidationRule::Required, ValidationRule::String])
            .environments([ENV_PRODUCTION]),
    ]
}

/// Returns default validation rules for the `cache` configuration section.
#[must_use]
pub fn cache() -> Vec<Rule> {
    vec![
        Rule::make("default").rules([ValidationRule::Required, ValidationRule::String]),
        Rule::make("prefix").rules([ValidationRule::Nullable, ValidationRule::String]),
    ]
}

/// Returns default validation rules for the `database` configuration section.
#[must_use]
pub fn database() -> Vec<Rule> {
    vec![
        Rule::make("default").rules([ValidationRule::Required, ValidationRule::String]),
        Rule::make("connections").rules([ValidationRule::Array]),
    ]
}

/// Returns default validation rules for the `mail` configuration section.
#[must_use]
pub fn mail() -> Vec<Rule> {
    vec![
        Rule::make("default").rules([ValidationRule::Required, ValidationRule::String]),
        Rule::make("from.address").rules([ValidationRule::Nullable, ValidationRule::Email]),
        Rule::make("from.name").rules([ValidationRule::Nullable, ValidationRule::String]),
    ]
}

/// Returns default validation rules for the `session` configuration section.
#[must_use]
pub fn session() -> Vec<Rule> {
    vec![
        Rule::make("driver").rules([ValidationRule::Required, ValidationRule::String]),
        Rule::make("lifetime").rules([ValidationRule::Integer, ValidationRule::Min(1.0)]),
        Rule::make("expire_on_close").rules([ValidationRule::Boolean]),
        Rule::make("encrypt").rules([ValidationRule::Boolean]),
        Rule::make("cookie").rules([ValidationRule::String]),
        Rule::make("http_only").rules([ValidationRule::Boolean]),
    ]
}

/// Returns default validation rules for the `logging` configuration section.
#[must_use]
pub fn logging() -> Vec<Rule> {
    vec![Rule::make("default").rules([ValidationRule::Required, ValidationRule::String])]
}

/// Returns default validation rules for the `queue` configuration section.
#[must_use]
pub fn queue() -> Vec<Rule> {
    vec![Rule::make("default").rules([ValidationRule::Required, ValidationRule::String])]
}

/// Returns default validation rules for the `filesystems` configuration section.
#[must_use]
pub fn filesystems() -> Vec<Rule> {
    vec![Rule::make("default").rules([ValidationRule::Required, ValidationRule::String])]
}

/// Returns a map of all built-in default rulesets keyed by section name.
#[must_use]
pub fn all() -> BTreeMap<String, Vec<Rule>> {
    let mut map = BTreeMap::new();
    map.insert("app".to_owned(), app());
    map.insert("cache".to_owned(), cache());
    map.insert("database".to_owned(), database());
    map.insert("mail".to_owned(), mail());
    map.insert("session".to_owned(), session());
    map.insert("logging".to_owned(), logging());
    map.insert("queue".to_owned(), queue());
    map.insert("filesystems".to_owned(), filesystems());
    map
}
