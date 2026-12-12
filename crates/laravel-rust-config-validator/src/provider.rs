//! Service provider registering [`AppConfigValidator`], the `config:validate` console
//! command, and optional boot-time configuration validation.
//!
//! PHP: `AshAllenDesign\ConfigValidator\Providers\ConfigValidatorProvider`.

use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::command::ValidateConfigCommand;
use crate::service::AppConfigValidator;

/// Registers [`AppConfigValidator`] and `config:validate`, optionally validating config on boot.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_config_validator::{
///     AppConfigValidator, ConfigValidatorServiceProvider, defaults,
/// };
///
/// let validator = AppConfigValidator::new()
///     .with_ruleset("app", defaults::app())
///     .validate_on_boot(true);
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(ConfigValidatorServiceProvider::new(validator));
/// });
/// ```
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ConfigValidatorServiceProvider {
    validator: AppConfigValidator,
}

impl ConfigValidatorServiceProvider {
    /// Creates a new provider with the given [`AppConfigValidator`] configuration.
    #[must_use]
    pub const fn new(validator: AppConfigValidator) -> Self {
        Self { validator }
    }
}

impl ServiceProvider for ConfigValidatorServiceProvider {
    fn register(&self, app: &mut Registrar) {
        let validator = self.validator.clone();
        app.commands().add::<ValidateConfigCommand>();
        app.singleton(move |app: Container| {
            let v = validator.clone().with_config(app.config().clone());
            async move { Ok(v) }
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        if !self.validator.validates_on_boot() {
            return Ok(());
        }

        let validator = app.resolve::<AppConfigValidator>().await?;
        validator
            .validate::<&str>(app.config(), &[], None)
            .map_err(|err| laravel::abort_with(500, err.to_string()))
    }
}
