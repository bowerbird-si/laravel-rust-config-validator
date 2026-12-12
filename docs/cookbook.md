# Cookbook

End-to-end recipes for validating typed configuration structs, filtering rules by environment, and running `config:validate` in CI.

## Validate a typed config struct at startup

**Goal:** Validate a custom Rust `Serialize` configuration struct before your application serves traffic.

```rust
use laravel_rust_config_validator::{ConfigValidator, ENV_PRODUCTION, Rule, ValidationRule};
use serde::Serialize;

#[derive(Serialize)]
struct BillingConfig {
    endpoint: String,
    timeout_seconds: u64,
}

fn check_billing(cfg: &BillingConfig) -> Result<(), String> {
    let mut validator = ConfigValidator::new(ENV_PRODUCTION);
    validator
        .validate_typed_config(
            "billing",
            cfg,
            vec![
                Rule::make("endpoint").rules([ValidationRule::Required, ValidationRule::Url]),
                Rule::make("timeout_seconds").rules([
                    ValidationRule::Required,
                    ValidationRule::Integer,
                    ValidationRule::Between(1.0, 120.0),
                ]),
            ],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}
```

**How it works:** `validate_typed_config` serializes your struct under the named section and evaluates each `Rule` against its fields. If serialization fails, it returns `ConfigValidatorError::Serialization`; if validation fails, it returns `ConfigValidatorError::InvalidConfigValue` without embedding any raw field values.

## Enforce production-only rules

**Goal:** Require `app.key` and disable debug mode in production while allowing local development without them.

```rust
use laravel_rust_config_validator::{ENV_PRODUCTION, Rule, ValidationRule};

let rules = vec![
    Rule::make("key")
        .rules([ValidationRule::Required, ValidationRule::String])
        .environments([ENV_PRODUCTION]),
    Rule::make("debug")
        .rules([ValidationRule::Required, ValidationRule::Boolean])
        .environments([ENV_PRODUCTION]),
];
```

**How it works:** Rules with an empty `environments` list run in every environment. Rules with one or more environments are skipped whenever the active environment does not match.

## Run `config:validate` in deploys

**Goal:** Validate specific config sections in CI or release scripts with an explicit environment override.

```shellscript
cargo run -- config:validate --files=app,mail --environment=production
```

The command exits with code `0` on pass and `1` on failure, printing only key names and failed rule messages.
