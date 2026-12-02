//! The routes, handlers and middleware: `Route::impersonate()`, `ImpersonateController` and
//! `ProtectFromImpersonation`.

use laravel::auth::Auth;
use laravel::http::{Next, Redirect, Request, Response, middleware};
use laravel::model::ComparableTo;
use laravel::routing::{Params, Router};
use laravel::session::Session;
use serde::de::DeserializeOwned;

use crate::impersonate::{Impersonate, ImpersonateManager};

fn redirect_to(target: &str) -> Redirect {
    if target == "back" {
        Redirect::back()
    } else {
        Redirect::to(target)
    }
}

/// Starts impersonating the user with key `id`: `ImpersonateController::take`. Gives a `403`
/// when the user impersonates themselves, already impersonates someone, or may not impersonate.
///
/// # Errors
///
/// Fails with a `401` for a guest, a `403` as above, and a `404` when there's no such user.
pub async fn take<U>(auth: Auth<U>, session: Session, Params(id): Params<U::Id>) -> laravel::Result<Redirect>
where
    U: Impersonate,
    U::Id: DeserializeOwned + ComparableTo<U::Key>,
{
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort(401));
    };
    laravel::abort_if(id == user.auth_id(), 403)?;
    laravel::abort_if(ImpersonateManager::is_impersonating(&session), 403)?;
    laravel::abort_if(!user.can_impersonate(), 403)?;

    let to = ImpersonateManager::find_user_by_id::<U>(id).await?;
    if to.can_be_impersonated() && ImpersonateManager::take(&auth, &session, &user, &to).await? {
        return Ok(redirect_to(&ImpersonateManager::take_redirect_to()));
    }
    Ok(Redirect::back())
}

/// Stops impersonating: `ImpersonateController::leave`. Gives a `403` when nobody is
/// impersonated.
///
/// # Errors
///
/// Fails with a `403` as above.
pub async fn leave<U>(auth: Auth<U>, session: Session) -> laravel::Result<Redirect>
where
    U: Impersonate,
    U::Id: ComparableTo<U::Key>,
{
    laravel::abort_if(!ImpersonateManager::is_impersonating(&session), 403)?;
    ImpersonateManager::leave(&auth, &session).await?;
    Ok(redirect_to(&ImpersonateManager::leave_redirect_to(&session)))
}

/// Registers the impersonation routes for the user type `U`, PHP's `Route::impersonate()`:
/// `GET /impersonate/take/{id}` and `GET /impersonate/leave`. Call it in the `web` group, with
/// your own middleware such as authentication:
///
/// ```ignore
/// routing.web(|route| {
///     laravel_impersonate::routes::<User>(route);
/// });
/// ```
pub fn routes<U>(route: &mut Router)
where
    U: Impersonate,
    U::Id: DeserializeOwned + ComparableTo<U::Key>,
{
    route.get("/impersonate/take/{id}", take::<U>);
    route.get("/impersonate/leave", leave::<U>);
}

/// Sends the request back while impersonating, so impersonators can't reach these routes:
/// `ProtectFromImpersonation`.
#[middleware]
pub async fn protect_from_impersonation(session: Session, request: Request, next: Next) -> Response {
    if ImpersonateManager::is_impersonating(&session) {
        return laravel::http::IntoResponse::into_response(Redirect::back());
    }
    next.run(request).await
}
