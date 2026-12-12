# Troubleshooting

Common errors returned by `laravel-rust-config-validator` and how to resolve them.

## `No config validation rulesets were found.`

- **Error:** `ConfigValidatorError::NoRulesetsFound`
- **Cause:** `ConfigValidator::run` or `config:validate` was invoked before any rulesets were registered.
- **Fix:** Register at least one ruleset with `validator.register_ruleset("app", defaults::app())` or `AppConfigValidator::new().with_ruleset(...)`.

## `No config validation ruleset found for section ...`

- **Error:** `ConfigValidatorError::UnknownSection { section }`
- **Cause:** `--files` or the `sections` slice requested a section name that was not registered.
- **Fix:** Check the section spelling or register the missing section on `AppConfigValidator`.

## `Invalid validation rule specification ...`

- **Error:** `ConfigValidatorError::InvalidRuleSpec { rule, reason }`
- **Cause:** `ValidationRule::parse` or `Rule::rule_strings` received an unsupported rule name or malformed parameter (such as `between:1` without an upper bound).
- **Fix:** Use the typed `ValidationRule` enum variants directly so invalid rules fail at compile time.

## A rule did not run in local development

- **Cause:** The rule specifies `.environments([ENV_PRODUCTION])`, so it is skipped when `APP_ENV` is `local` or `testing`.
- **Fix:** Pass `--environment=production` to `config:validate` to test production rules locally, or remove `.environments(...)` to run the rule in all environments.
