# Impersonate for Laravel Rust

`laravel-impersonate` is a port of [404labfr/laravel-impersonate](https://github.com/404labfr/laravel-impersonate) (`lab404/laravel-impersonate`) to [Laravel Rust](https://crates.io/crates/laravel-rust). It lets a user, such as an admin, log in as another user and come back.

> [!NOTE]
> This is a community port maintained by [Rivervo](https://github.com/rivervo). It is not an official package of lab404. It follows lab404/laravel-impersonate **1.7.8**: the same take and leave routes and checks, permission methods, session key, events, redirects and protection middleware, with Rust naming. All credit for the design goes to Marceau Casals and the package's contributors.

- [Installation](#installation)
- [Making a user able to impersonate](#making-a-user-able-to-impersonate)
- [Routes](#routes)
- [Using the manager](#using-the-manager)
- [Protecting routes](#protecting-routes)
- [Events](#events)
- [Settings](#settings)
- [Testing](#testing)
- [Differences from PHP](#differences-from-php)
- [Not yet ported (planned for a later release)](#not-yet-ported-planned-for-a-later-release)
- [License](#license)

## Installation

```shell
cargo add laravel-impersonate
```

Register the service provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_impersonate::ImpersonateServiceProvider);
    })
```

## Making a user able to impersonate

Implement `Impersonate` on your user model. By default everyone may impersonate and be impersonated, as in PHP, so override the checks:

```rust
use laravel_impersonate::Impersonate;

impl Impersonate for User {
    fn can_impersonate(&self) -> bool {
        self.is_admin
    }

    fn can_be_impersonated(&self) -> bool {
        !self.is_admin
    }
}
```

## Routes

Register the routes, PHP's `Route::impersonate()`, in the `web` group:

```rust
routing.web(|route| {
    laravel_impersonate::routes::<User>(route);
});
```

- `GET /impersonate/take/{id}` starts impersonating the user with that key. It gives a `401` for a guest and a `403` when the user would impersonate themselves, already impersonates someone, or may not impersonate. A user who may not be impersonated sends the request back.
- `GET /impersonate/leave` returns to the impersonator, or gives a `403` when nobody is impersonated.

To use your own URIs or middleware, register the `take::<User>` and `leave::<User>` handlers yourself.

## Using the manager

```rust
use laravel_impersonate::ImpersonateManager;

pub async fn impersonate(auth: Auth<User>, session: Session, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let admin = auth.user().await?.expect("logged in");
    let user = ImpersonateManager::find_user_by_id::<User>(id).await?;
    ImpersonateManager::take(&auth, &session, &admin, &user).await?;
    Ok(Redirect::to("/"))
}

ImpersonateManager::is_impersonating(&session);
ImpersonateManager::impersonator::<User>(&session).await?;
ImpersonateManager::leave(&auth, &session).await?;
```

In templates, check the session key (`impersonated_by` by default) to show a "leave impersonation" link.

## Protecting routes

The `protect_from_impersonation` middleware sends impersonators back, PHP's `ProtectFromImpersonation`:

```rust
route.get("/billing", billing::show).middleware(laravel_impersonate::protect_from_impersonation);
```

## Events

`TakeImpersonation<User>` and `LeaveImpersonation<User>` carry the impersonator and the impersonated user.

## Settings

The `ImpersonateConfig` section is PHP's `config/laravel-impersonate.php`:

| Field | Default |
| --- | --- |
| `session_key` | `impersonated_by` |
| `take_redirect_to` | `/` (`back` goes back) |
| `leave_redirect_to` | `/` (`back` goes back) |

A page stored in the session under `laravel-impersonate:leave_redirect_to` wins once, as in PHP.

## Testing

```shell
cargo test --all-features
```

## Differences from PHP

- Laravel Rust has one session guard, so the guard settings (`session_guard`, `session_guard_using`, `default_impersonator_guard`) and the `{guardName}` route parameter aren't needed.
- Taking and leaving log in through the session guard, which gives the session a new ID; PHP's `quietLogin` keeps it. Laravel Rust has no quiet login, so since laravel-rust 0.4 taking and leaving also fire the session guard's `laravel::auth::events::LoggedIn` and `UserAuthenticated` events, which PHP's `quietLogin` doesn't. A listener that should ignore impersonation (a "new sign-in" email, a login audit log) can check the session for the `session_key` (`impersonated_by`) or listen for `TakeImpersonation` and `LeaveImpersonation`. No logout events are fired.
- Remember me: taking and leaving don't remember anyone. Since laravel-rust 0.4 the session guard forgets a remember cookie it can't read, such as one issued before the upgrade, when it reads the impersonator's request.
- The impersonator's remember cookie isn't moved into the session and back: logging the other user in leaves it untouched.
- Redirect settings are URLs; PHP also accepts route names.
- The Blade directives `@impersonating`, `@canImpersonate` and `@canBeImpersonated` aren't ported; check the session key and the trait methods in your handler instead.

## Not yet ported (planned for a later release)

- Blade-like helpers for templates.
- Several guards (`guardName`), when Laravel Rust supports more than one session guard.

## License

MIT. See [LICENSE.md](LICENSE.md).
