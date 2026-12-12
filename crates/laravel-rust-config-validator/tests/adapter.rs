#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Integration tests for the Laravel for Rust 0.3 adapter: service provider, boot-time
//! validation, `config:validate` console command, and typed config validation.

use laravel::Application;
use laravel::config::Env;
use laravel::testing::MakesConsoleRequests;
use laravel_rust_config_validator::{
    AppConfigValidator, ConfigValidator, ConfigValidatorServiceProvider, ENV_PRODUCTION, Rule,
    ValidationRule, defaults,
};
use serde::Serialize;
use serde_json::json;

fn build_app(validator: AppConfigValidator) -> Application {
    Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(ConfigValidatorServiceProvider::new(validator));
        })
        .create()
}

#[tokio::test]
async fn provider_boots_when_config_is_valid() {
    let validator = AppConfigValidator::new()
        .with_ruleset(
            "app",
            vec![Rule::make("name").rules([ValidationRule::Required, ValidationRule::String])],
        )
        .validate_on_boot(true);

    let app = build_app(validator);
    let booted = app.boot().await;
    assert!(booted.is_ok(), "valid config should boot: {:?}", booted.err());
}

#[tokio::test]
async fn provider_aborts_boot_on_invalid_config_without_leaking_secret() {
    let synthetic_secret = "SYNTHETIC_SECRET_BOOT_VALUE_NEVER_LEAK";
    let validator = AppConfigValidator::new()
        .with_section_value("billing", json!({ "api_key": synthetic_secret }))
        .with_ruleset(
            "billing",
            vec![Rule::make("api_key").rules([ValidationRule::Required, ValidationRule::Uuid])],
        )
        .validate_on_boot(true);

    let app = build_app(validator);
    let err = app.boot().await.expect_err("invalid config must fail boot");

    let msg = err.to_string();
    assert!(msg.contains("billing.api_key"), "expected key name in: {msg}");
    assert!(
        !msg.contains(synthetic_secret),
        "boot error must never leak secret value: {msg}"
    );
}

#[tokio::test]
async fn validate_report_filters_sections_and_environment() {
    let validator = AppConfigValidator::new()
        .with_section_value("app", json!({ "name": "Example App" }))
        .with_section_value("mail", json!({ "host": "" }))
        .with_ruleset(
            "app",
            vec![Rule::make("name").rules([ValidationRule::Required, ValidationRule::String])],
        )
        .with_ruleset(
            "mail",
            vec![
                Rule::make("host")
                    .rules([ValidationRule::Required, ValidationRule::String])
                    .environments([ENV_PRODUCTION]),
            ],
        );

    let app = build_app(validator);
    app.boot().await.expect("app boots");

    // Run `config:validate` via Laravel console test harness:
    // 1. In local env, production-only mail.host rule is skipped -> passes (exit 0)
    app.command("config:validate --files=mail --environment=local")
        .await
        .assert_exit_code(0);

    // 2. In production env, mail.host fails (exit 1)
    app.command("config:validate --files=mail --environment=production")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("mail.host");

    // 3. Filtering to "app" passes even in production (exit 0)
    app.command("config:validate --files=app --environment=production")
        .await
        .assert_exit_code(0);
}

#[test]
fn typed_config_struct_validation_at_startup() {
    #[derive(Serialize)]
    struct BillingConfig {
        endpoint: String,
        timeout_seconds: u64,
    }

    let cfg = BillingConfig {
        endpoint: "https://billing.example.com".to_owned(),
        timeout_seconds: 30,
    };

    let mut validator = ConfigValidator::new(ENV_PRODUCTION);
    let passed = validator
        .validate_typed_config(
            "billing",
            &cfg,
            vec![
                Rule::make("endpoint").rules([ValidationRule::Required, ValidationRule::Url]),
                Rule::make("timeout_seconds").rules([
                    ValidationRule::Required,
                    ValidationRule::Integer,
                    ValidationRule::Between(1.0, 120.0),
                ]),
            ],
        )
        .expect("typed config passes");
    assert!(passed);

    // Default rulesets are available and non-empty
    assert!(!defaults::all().is_empty());
}
