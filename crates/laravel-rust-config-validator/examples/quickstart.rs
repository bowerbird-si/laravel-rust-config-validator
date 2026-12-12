//! Quick-start example for `laravel-rust-config-validator`.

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
