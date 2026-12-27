# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-config-validator = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-config-validator = "0.4"
```

If you use only `laravel-rust-config-validator-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The README's status line says the package is released and names the current version.

### Migration from 0.2

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-config-validator = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-config-validator = "0.3"
```

If you use only `laravel-rust-config-validator-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-config-validator = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-config-validator = "0.2"
```

If you use only `laravel-rust-config-validator-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.2] - 2026-12-13

### Changed

- Tighten `README.md` and `docs/security.md` to describe only this package's command output and redaction guarantees.

## [0.1.1] - 2026-12-13

### Changed

- Tighten migration guide and parity notes to describe only this package's command output behavior.
- Upgrade the package kit to v0.3.21.

## [0.1.0] - 2026-12-12

### Added

- The package scaffold.
- implement config validator core, PHP parity fixtures, Laravel 0.3 adapter, and docs
