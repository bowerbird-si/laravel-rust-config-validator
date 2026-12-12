#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Conformance tests comparing `laravel-rust-config-validator-core` against PHP-generated
//! fixtures from `ashallendesign/laravel-config-validator` v3.0.0.

use std::collections::BTreeMap;
use std::path::PathBuf;

use laravel_rust_config_validator_core::{
    ConfigValidator, ConfigValidatorError, ENV_LOCAL, ENV_PRODUCTION, ENV_TESTING, Rule, ValidationRule,
};
use serde_json::Value;

fn load_json(rel: &str) -> Value {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let path = manifest_dir.join("../..").join(rel);
    let raw = std::fs::read_to_string(&path).expect("fixture file readable");
    serde_json::from_str(&raw).expect("valid JSON")
}

fn find_case<'a>(doc: &'a Value, id: &str) -> &'a Value {
    doc["cases"]
        .as_array()
        .expect("cases array")
        .iter()
        .find(|c| c["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("missing case {id}"))
}

fn build_rule_groups(case: &Value) -> BTreeMap<String, Vec<Rule>> {
    let mut groups = BTreeMap::new();
    let Some(obj) = case["rule_groups"].as_object() else {
        return groups;
    };
    for (section, defs) in obj {
        let mut rules = Vec::new();
        for def in defs.as_array().expect("rule defs array") {
            let field = def["field"].as_str().expect("field string");
            let mut rule = Rule::make(field);
            if let Some(arr) = def["rules"].as_array() {
                for r in arr {
                    let s = r.as_str().expect("rule string");
                    if s == "__closure_non_empty_upper__" {
                        rule = rule.custom("custom", |attr, val| {
                            let valid = val
                                .and_then(Value::as_str)
                                .is_some_and(|text| !text.is_empty() && text == text.to_uppercase());
                            if valid {
                                Ok(())
                            } else {
                                Err(format!("The {attr} must be a non-empty uppercase string."))
                            }
                        });
                    } else {
                        rule = rule.rules([ValidationRule::parse(s).expect("valid rule spec")]);
                    }
                }
            }
            if let Some(msgs) = def["messages"].as_object() {
                let pairs: Vec<(String, String)> = msgs
                    .iter()
                    .map(|(k, v)| (k.clone(), v.as_str().expect("msg string").to_owned()))
                    .collect();
                rule = rule.messages(pairs);
            }
            if let Some(envs) = def["environments"].as_array() {
                let list: Vec<String> = envs
                    .iter()
                    .map(|e| e.as_str().expect("env string").to_owned())
                    .collect();
                rule = rule.environments(list);
            }
            rules.push(rule);
        }
        groups.insert(section.clone(), rules);
    }
    groups
}

fn assert_run_inline_matches(case_id: &str) {
    let cases = load_json("conformance/cases/config_validator.json");
    let fixtures = load_json("conformance/fixtures/config_validator.json");

    let case = find_case(&cases, case_id);
    let expected = &find_case(&fixtures, case_id)["out"];

    let env = case["env"].as_str().unwrap_or("production");
    let config = &case["config"];
    let throw_on_failure = case["throw_on_failure"].as_bool().unwrap_or(true);
    let groups = build_rule_groups(case);

    let mut validator = ConfigValidator::new(env);
    validator.throw_on_failure(throw_on_failure);

    let result = validator.run_inline(config, groups);

    match result {
        Ok(passed) => {
            assert_eq!(
                passed,
                expected["passed"].as_bool().expect("passed bool"),
                "case {case_id}"
            );
            assert!(
                !expected["threw"].as_bool().expect("threw bool"),
                "case {case_id}"
            );
            assert_errors_match(case_id, validator.errors(), &expected["errors"]);
        }
        Err(ConfigValidatorError::InvalidConfigValue {
            first_message,
            errors,
        }) => {
            assert!(expected["threw"].as_bool().expect("threw bool"), "case {case_id}");
            assert_eq!(
                Some(first_message.as_str()),
                expected["exception_message"].as_str(),
                "case {case_id}"
            );
            assert_errors_match(case_id, &errors, &expected["errors"]);
        }
        Err(other) => panic!("unexpected error for {case_id}: {other}"),
    }
}

fn assert_errors_match(case_id: &str, actual: &BTreeMap<String, Vec<String>>, expected: &Value) {
    if expected.is_array() {
        assert!(
            actual.is_empty(),
            "case {case_id}: expected no errors, got {actual:?}"
        );
        return;
    }
    let exp_obj = expected.as_object().expect("expected errors object");
    assert_eq!(
        actual.len(),
        exp_obj.len(),
        "case {case_id}: error key count mismatch"
    );
    for (k, exp_msgs) in exp_obj {
        let exp_vec: Vec<String> = exp_msgs
            .as_array()
            .expect("messages array")
            .iter()
            .map(|v| v.as_str().expect("msg str").to_owned())
            .collect();
        assert_eq!(
            actual.get(k),
            Some(&exp_vec),
            "case {case_id}: mismatch for key {k}"
        );
    }
}

#[test]
fn rule_builder_chaining_and_getters() {
    let cases = load_json("conformance/cases/config_validator.json");
    let fixtures = load_json("conformance/fixtures/config_validator.json");
    let case = find_case(&cases, "rule-builder-chaining-and-getters");
    let expected = &find_case(&fixtures, "rule-builder-chaining-and-getters")["out"];

    let mut rule = Rule::make(case["field"].as_str().expect("field"));
    for call in case["rule_calls"].as_array().expect("rule_calls") {
        let specs: Vec<&str> = call
            .as_array()
            .expect("rules")
            .iter()
            .map(|v| v.as_str().expect("str"))
            .collect();
        rule = rule.rule_strings(specs).expect("valid rules");
    }
    for call in case["message_calls"].as_array().expect("message_calls") {
        let pairs: Vec<(String, String)> = call
            .as_object()
            .expect("msgs")
            .iter()
            .map(|(k, v)| (k.clone(), v.as_str().expect("str").to_owned()))
            .collect();
        rule = rule.messages(pairs);
    }
    for call in case["environment_calls"].as_array().expect("env_calls") {
        let envs: Vec<String> = call
            .as_array()
            .expect("envs")
            .iter()
            .map(|v| v.as_str().expect("str").to_owned())
            .collect();
        rule = rule.environments(envs);
    }

    assert_eq!(
        rule.field_name(),
        expected["field_name"].as_str().expect("field_name")
    );
    let rule_names: Vec<&str> = rule.get_rules().iter().map(ValidationRule::rule_name).collect();
    let exp_rules: Vec<&str> = expected["rules"]
        .as_array()
        .expect("rules")
        .iter()
        .map(|v| v.as_str().expect("str"))
        .collect();
    assert_eq!(rule_names, exp_rules);
    assert_eq!(
        ENV_PRODUCTION,
        expected["env_constants"]["production"].as_str().expect("prod")
    );
    assert_eq!(
        ENV_LOCAL,
        expected["env_constants"]["local"].as_str().expect("local")
    );
    assert_eq!(
        ENV_TESTING,
        expected["env_constants"]["testing"].as_str().expect("testing")
    );
}

#[test]
fn run_inline_valid_basic() {
    assert_run_inline_matches("run-inline-valid-basic");
}

#[test]
fn run_inline_invalid_throws_first_error() {
    assert_run_inline_matches("run-inline-invalid-throws-first-error");
}

#[test]
fn run_inline_invalid_no_throw_collects_errors() {
    assert_run_inline_matches("run-inline-invalid-no-throw-collects-errors");
}

#[test]
fn run_inline_preserves_dotted_key_names() {
    assert_run_inline_matches("run-inline-preserves-dotted-key-names");
}

#[test]
fn run_inline_env_filter_skips_non_matching() {
    assert_run_inline_matches("run-inline-env-filter-skips-non-matching");
}

#[test]
fn run_inline_env_filter_applies_matching() {
    assert_run_inline_matches("run-inline-env-filter-applies-matching");
}

#[test]
fn run_inline_custom_messages() {
    assert_run_inline_matches("run-inline-custom-messages");
}

#[test]
fn run_inline_nullable_allows_null() {
    assert_run_inline_matches("run-inline-nullable-allows-null");
}

#[test]
fn run_inline_nullable_validates_when_present() {
    assert_run_inline_matches("run-inline-nullable-validates-when-present");
}

#[test]
fn run_inline_in_and_not_in_rules() {
    assert_run_inline_matches("run-inline-in-and-not-in-rules");
}

#[test]
fn run_inline_integer_numeric_min_max_between() {
    assert_run_inline_matches("run-inline-integer-numeric-min-max-between");
}

#[test]
fn run_inline_custom_closure_rule() {
    assert_run_inline_matches("run-inline-custom-closure-rule");
}

#[test]
fn run_inline_array_and_timezone_and_email() {
    assert_run_inline_matches("run-inline-array-and-timezone-and-email");
}

#[test]
fn run_registered_rulesets_and_missing_ruleset_errors() {
    let mut validator = ConfigValidator::new("production");
    let config = serde_json::json!({ "app": { "name": "Example" } });
    assert!(matches!(
        validator.run::<&str>(&config, &[]),
        Err(ConfigValidatorError::NoRulesetsFound)
    ));

    validator.register_ruleset(
        "app",
        vec![Rule::make("name").rules([ValidationRule::Required, ValidationRule::String])],
    );
    assert!(validator.run(&config, &["app"]).expect("passes"));
    assert!(matches!(
        validator.run(&config, &["missing"]),
        Err(ConfigValidatorError::UnknownSection { .. })
    ));
}
