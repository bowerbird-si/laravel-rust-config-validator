# Security

How `laravel-rust-config-validator` protects sensitive configuration values during validation and reporting.

## Never prints raw config values

Application configuration routinely contains secrets such as `APP_KEY`, database passwords, mail credentials, and third-party API tokens.

Unlike PHP's `validate-config.blade.php` view, `laravel-rust-config-validator` never embeds raw configuration values in:

- `ConfigValidatorError` messages or `Display` output;
- `ConfigValidator::errors()` maps;
- `format_validation_report` and `config:validate` console output.

Only the dotted config key name (for example `database.password`) and the failed rule message are emitted.

## Custom closure rules

When writing a custom closure rule via `Rule::custom`, return messages that name only the attribute and the violated constraint—never format the raw `Option<&Value>` into the error string.

## Reporting a vulnerability

Report security vulnerabilities privately through GitHub as described in [SECURITY.md](../SECURITY.md).
