# Migrating from PHP

Mapping from `ashallendesign/laravel-config-validator` v3.0.0 to `laravel-rust-config-validator`, including deliberate differences.

## API mapping

| PHP (`ashallendesign/laravel-config-validator`) | Rust (`laravel-rust-config-validator`) |
| --- | --- |
| `Rule::make('url')->rules(['required', 'url'])` | `Rule::make("url").rules([ValidationRule::Required, ValidationRule::Url])` |
| `Rule::make('url')->messages(['required' => '...'])` | `Rule::make("url").messages([("required", "...")])` |
| `Rule::make('key')->environments([Rule::ENV_PRODUCTION])` | `Rule::make("key").environments([ENV_PRODUCTION])` |
| `$validator->throwExceptionOnFailure(false)` | `validator.throw_on_failure(false)` |
| `$validator->runInline($ruleGroups)` | `validator.run_inline(&config, rule_groups)` |
| `$validator->run(['app'], $path)` | `validator.run(&config, &["app"])` |
| `$validator->errors()` | `validator.errors()` |
| `php artisan config:validate --files=app` | `config:validate --files=app --environment=production` |
| `vendor:publish --tag=config-validator-defaults-laravel-13` | `defaults::app()`, `defaults::all()` |

## Deliberate differences

1. **Rulesets are Rust code, not PHP files (`validator.run`, `command.make-config-validation`):**
   Instead of `require`-ing `config-validation/*.php` files at runtime, register rulesets in Rust with `ConfigValidator::register_ruleset` or `AppConfigValidator::with_ruleset`. Section filtering by name (`--files=app,mail`) works the same way.
2. **No raw config values in command output (`command.config-validate-no-value-leak`):**
   PHP's `validate-config.blade.php` prints `Value: {{ config($configField) }}`. Because config frequently holds secrets (app keys, database passwords, API tokens), this port never prints raw config values in error messages or console output.
