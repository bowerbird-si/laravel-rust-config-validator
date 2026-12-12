#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Security tests ensuring secret configuration values never leak into errors or reports.

use laravel_rust_config_validator_core::{ConfigValidator, Rule, ValidationRule, format_validation_report};
use serde_json::json;

#[test]
fn error_messages_and_reports_never_leak_secret_values() {
    let secret_app_key = "base64:SUPER_SECRET_SYNTHETIC_APP_KEY_DO_NOT_LEAK_999";
    let secret_db_pass = "SYNTHETIC_DB_PASSWORD_SECRET_VALUE_888";
    let secret_api_token = "tok_synthetic_secret_value_777";

    let config = json!({
        "app": {
            "key": secret_app_key,
            "url": secret_api_token
        },
        "database": {
            "password": secret_db_pass
        }
    });

    let mut validator = ConfigValidator::new("production");
    validator.throw_on_failure(false);
    let passed = validator
        .run_inline(
            &config,
            [
                (
                    "app",
                    vec![
                        Rule::make("key").rules([ValidationRule::Required, ValidationRule::Uuid]),
                        Rule::make("url").rules([ValidationRule::Required, ValidationRule::Url]),
                    ],
                ),
                (
                    "database",
                    vec![Rule::make("password").rules([ValidationRule::Required, ValidationRule::Integer])],
                ),
            ],
        )
        .expect("no-throw mode returns Ok(false)");

    assert!(!passed);
    assert_eq!(validator.errors().len(), 3);

    let report = format_validation_report(validator.errors());
    let debug_errors = format!("{:?}", validator.errors());

    for secret in [secret_app_key, secret_db_pass, secret_api_token] {
        assert!(!report.contains(secret), "report leaked secret value: {report}");
        assert!(
            !debug_errors.contains(secret),
            "error map leaked secret value: {debug_errors}"
        );
    }

    assert!(report.contains("app.key"));
    assert!(report.contains("app.url"));
    assert!(report.contains("database.password"));
}

#[test]
fn custom_closure_and_serializer_and_non_finite_security_checks() {
    let secret = "SYNTHETIC_CLOSURE_SECRET_555";
    let config = json!({ "app": { "secret": secret, "ratio": "NaN" } });

    let mut validator = ConfigValidator::new("production");
    validator.throw_on_failure(false);
    let passed = validator
        .run_inline(
            &config,
            [(
                "app",
                vec![
                    Rule::make("secret").custom("leaky", |_attr, val| {
                        Err(format!(
                            "bad value: {}",
                            val.and_then(|v| v.as_str()).unwrap_or("")
                        ))
                    }),
                    Rule::make("ratio").rules([
                        ValidationRule::Numeric,
                        ValidationRule::Min(0.0),
                        ValidationRule::Max(100.0),
                        ValidationRule::Between(0.0, 100.0),
                    ]),
                ],
            )],
        )
        .expect("no-throw returns Ok(false)");

    assert!(!passed);
    let report = format_validation_report(validator.errors());
    assert!(!report.contains(secret), "custom rule leaked secret: {report}");
    assert!(validator.errors().contains_key("app.ratio"));
    assert!(ValidationRule::parse("min:NaN").is_err());
    assert!(ValidationRule::parse("max:inf").is_err());

    struct FailingSecret;
    impl serde::Serialize for FailingSecret {
        fn serialize<S: serde::Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom("SYNTHETIC_SER_SECRET_444"))
        }
    }

    let err = validator
        .validate_typed_config("billing", &FailingSecret, vec![])
        .expect_err("failing serializer must return error");
    assert!(!err.to_string().contains("SYNTHETIC_SER_SECRET_444"));
}
