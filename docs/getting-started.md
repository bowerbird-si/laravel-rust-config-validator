# Getting started

Install `laravel-rust-config-validator`, define your first configuration ruleset, and wire boot-time validation into a Laravel for Rust application.

## Installation

Add the crate to your project:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-config-validator laravel-rust-config-validator
```

If you only need the framework-free validator core without `laravel-rust`:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-config-validator laravel-rust-config-validator-core
```

## Minimal example

This example matches `examples/quickstart.rs` and runs without a database or HTTP server:

```rust
use laravel_rust_config_validator::{
    ConfigValidator, ENV_PRODUCTION, Rule, ValidationRule, format_validation_report,
};
use serde_json::json;

fn main() {
    let config = json!({
        "app": {
            "name": "Example App",
            "url": "https://example.com",
            "debug": false
        }
    });

    let mut validator = ConfigValidator::new(ENV_PRODUCTION);
    validator.register_ruleset(
        "app",
        vec![
            Rule::make("name").rules([ValidationRule::Required, ValidationRule::String]),
            Rule::make("url").rules([ValidationRule::Required, ValidationRule::Url]),
            Rule::make("debug")
                .rules([ValidationRule::Required, ValidationRule::Boolean])
                .environments([ENV_PRODUCTION]),
        ],
    );

    match validator.run::<&str>(&config, &[]) {
        Ok(true) => println!("{}", format_validation_report(validator.errors())),
        Ok(false) => println!("{}", format_validation_report(validator.errors())),
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
```

## Laravel for Rust setup

Register `ConfigValidatorServiceProvider` with your `Application` builder to enable `config:validate` and optional boot-time validation:

```rust
use laravel::Application;
use laravel_rust_config_validator::{
    AppConfigValidator, ConfigValidatorServiceProvider, defaults,
};

let validator = AppConfigValidator::new()
    .with_ruleset("app", defaults::app())
    .validate_on_boot(true);

let _builder = Application::configure().with_providers(|providers| {
    providers.add(ConfigValidatorServiceProvider::new(validator));
});
```

## Next

- [Cookbook](cookbook.md) for boot checks, typed config structs, and custom rules.
- [Migrating from PHP](migrating-from-php.md) for PHP-to-Rust equivalents and differences.
