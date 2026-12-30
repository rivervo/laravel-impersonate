# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## 0.6.0 — 2026-12-30

### Changed

- Requires laravel-rust 0.7 (`laravel-rust = "0.7"`), skipping 0.6. The crate needed no code changes: it has no table of its own (the impersonator is kept in the session) and logs the impersonated user in with Laravel's `login`, which neither throttles nor asks for a second factor. Applications on laravel-rust 0.5 keep using 0.5.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.7.0/docs/upgrade.md), through its 0.6 section.
- Dependency updates in the lockfile, including tokio 1.55.1, reqwest 0.13.6 and thiserror 2.0.27.

## 0.5.0 — 2026-12-24

### Changed

- Requires laravel-rust 0.5 (`laravel-rust = "0.5"`). The crate needed no code changes; it builds no rate-limit keys of its own. Applications on laravel-rust 0.4 keep using 0.4.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.5.0/docs/upgrade.md).
- Dependency updates in the lockfile, including tokio 1.55.0 and libc 0.2.192.

## 0.4.0 — 2026-12-17

### Changed

- Requires laravel-rust 0.4 (`laravel-rust = "0.4"`). The crate needed no code changes. Applications on laravel-rust 0.3 keep using 0.3.x. Thanks @MElkmeshi, #1.
- Login events: in laravel-rust 0.4 every session login fires `laravel::auth::events::LoggedIn` and `UserAuthenticated`, and Laravel Rust has no quiet login, so taking and leaving an impersonation now fire them too (PHP's `quietLogin` doesn't). Applications whose listeners send "new sign-in" notifications or write login audit entries should skip impersonated sessions, for example by checking the session for `impersonated_by` (the `session_key`). To make that possible, `take` now stores the impersonator in the session before logging the other user in, as PHP does, and removes it again if the login fails.
- Remember me: in laravel-rust 0.4 the remember cookie carries its expiry, and cookies issued before the upgrade stop working (the user signs in again once the session expires). The impersonator's remember cookie is still left as it is while impersonating; taking and leaving never issue one.

## 0.3.0 — 2026-12-09

### Changed

- Requires laravel-rust 0.3 (unified database API without sqlx). Applications on laravel-rust 0.2 keep using 0.2.x.

## 0.2.0 — 2026-12-04

- Requires laravel-rust 0.2. Its `laravel::db::migrations!` macro is now declared at module level (`laravel::db::migrations!(fn migrations = "...");`), so applications on laravel-rust 0.1 stay on the previous release.

## 0.1.0 — 2026-12-02

First release.
