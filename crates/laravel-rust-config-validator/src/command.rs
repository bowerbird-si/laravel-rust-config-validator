//! The `config:validate` console command.
//!
//! PHP: `AshAllenDesign\ConfigValidator\Console\Commands\ValidateConfigCommand`.

use crate::service::AppConfigValidator;
use laravel::console::{Console, clap, command};
use laravel::container::Inject;

/// Validate the application configuration against registered rulesets.
///
/// PHP: `php artisan config:validate --files=... --environment=...`
/// (`AshAllenDesign\ConfigValidator\Console\Commands\ValidateConfigCommand`).
///
/// Security: never prints raw configuration values in output—only key names and failed rule
/// messages.
#[derive(Debug, clap::Parser)]
#[command(name = "config:validate", about = "Validate the application config.")]
pub struct ValidateConfigCommand {
    /// Comma-separated or repeated config section names to validate (validates all when omitted).
    #[arg(long = "files", value_delimiter = ',')]
    pub files: Vec<String>,

    /// Override the application environment used for environment-scoped rules.
    #[arg(long = "environment")]
    pub environment: Option<String>,
}

#[command]
impl ValidateConfigCommand {
    async fn handle(
        self,
        console: &mut Console,
        validator: Inject<AppConfigValidator>,
    ) -> laravel::Result<u8> {
        let Some(config) = validator.bound_config() else {
            console.error("ConfigValidatorServiceProvider did not bind application config.");
            return Ok(1);
        };
        match validator.validate_report(config, &self.files, self.environment.as_deref()) {
            Ok((true, report)) => {
                console.info(report);
                Ok(0)
            }
            Ok((false, report)) => {
                console.error(report);
                Ok(1)
            }
            Err(err) => {
                console.error(err.to_string());
                Ok(1)
            }
        }
    }
}
