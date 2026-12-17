//! `Impersonate` and `ImpersonateManager`: the PHP package's trait and service.

use laravel::auth::{Auth, Authenticatable};
use laravel::event::Event;
use laravel::model::{__query, Model};
use laravel::session::Session;

use crate::config;

/// The session key that keeps the page to return to after leaving:
/// `laravel-impersonate:leave_redirect_to`.
pub const LEAVE_REDIRECT_TO_KEY: &str = "laravel-impersonate:leave_redirect_to";

/// A user that can impersonate others and be impersonated: the PHP package's `Impersonate` trait.
/// Implement it with an empty `impl Impersonate for User {}`, or override the checks:
///
/// ```ignore
/// impl Impersonate for User {
///     fn can_impersonate(&self) -> bool {
///         self.is_admin
///     }
///
///     fn can_be_impersonated(&self) -> bool {
///         !self.is_admin
///     }
/// }
/// ```
pub trait Impersonate: Authenticatable + Model<Key = <Self as Authenticatable>::Id> {
    /// Whether this user may impersonate others: `canImpersonate`.
    fn can_impersonate(&self) -> bool {
        true
    }

    /// Whether others may impersonate this user: `canBeImpersonated`.
    fn can_be_impersonated(&self) -> bool {
        true
    }
}

/// An impersonation began: `TakeImpersonation`.
#[derive(Debug, Clone, Event)]
pub struct TakeImpersonation<U> {
    /// The user who impersonates.
    pub impersonator: U,
    /// The user being impersonated.
    pub impersonated: U,
}

/// An impersonation ended: `LeaveImpersonation`.
#[derive(Debug, Clone, Event)]
pub struct LeaveImpersonation<U> {
    /// The user who impersonated.
    pub impersonator: U,
    /// The user who was impersonated.
    pub impersonated: U,
}

/// Takes and leaves impersonations: the PHP package's `ImpersonateManager`.
pub struct ImpersonateManager;

impl ImpersonateManager {
    /// The user with key `id`: `findUserById`.
    ///
    /// # Errors
    ///
    /// Fails with `ModelNotFound` (a `404`) when there's no such user.
    pub async fn find_user_by_id<U: Impersonate>(id: U::Id) -> laravel::Result<U>
    where
        U::Id: laravel::model::ComparableTo<U::Key>,
    {
        __query::<U>().find_or_fail(id).await
    }

    /// Whether the session is impersonating someone: `isImpersonating`.
    #[must_use]
    pub fn is_impersonating(session: &Session) -> bool {
        session.has(&config::current().session_key)
    }

    /// The impersonator's key: `getImpersonatorId`.
    #[must_use]
    pub fn impersonator_id<U: Impersonate>(session: &Session) -> Option<U::Id> {
        session.get(&config::current().session_key)
    }

    /// The impersonator: `getImpersonator`.
    ///
    /// # Errors
    ///
    /// Fails when the impersonator can't be found.
    pub async fn impersonator<U: Impersonate>(session: &Session) -> laravel::Result<Option<U>>
    where
        U::Id: laravel::model::ComparableTo<U::Key>,
    {
        match Self::impersonator_id::<U>(session) {
            Some(id) => Ok(Some(Self::find_user_by_id::<U>(id).await?)),
            None => Ok(None),
        }
    }

    /// Logs `to` in in place of `from`, remembering `from` in the session: `take`. Returns
    /// whether it worked, and dispatches [`TakeImpersonation`] when it did. The session holds
    /// `from` before the login, so listeners of the session guard's `LoggedIn` event can tell an
    /// impersonation from a sign-in.
    ///
    /// # Errors
    ///
    /// Fails when dispatching the event fails.
    pub async fn take<U: Impersonate>(auth: &Auth<U>, session: &Session, from: &U, to: &U) -> laravel::Result<bool> {
        let key = config::current().session_key;
        // Before the login, as PHP does, so the session guard's login listeners see the impersonation.
        session.put(&key, from.auth_id());
        if auth.login(to).await.is_err() {
            session.forget(&key);
            return Ok(false);
        }
        laravel::event::dispatch(TakeImpersonation {
            impersonator: from.clone(),
            impersonated: to.clone(),
        })
        .await?;
        Ok(true)
    }

    /// Logs the impersonator back in: `leave`. Returns whether it worked, and dispatches
    /// [`LeaveImpersonation`] when it did.
    ///
    /// # Errors
    ///
    /// Fails when dispatching the event fails.
    pub async fn leave<U: Impersonate>(auth: &Auth<U>, session: &Session) -> laravel::Result<bool>
    where
        U::Id: laravel::model::ComparableTo<U::Key>,
    {
        let Ok(Some(impersonated)) = auth.user().await else {
            return Ok(false);
        };
        let Ok(Some(impersonator)) = Self::impersonator::<U>(session).await else {
            return Ok(false);
        };
        if auth.login(&impersonator).await.is_err() {
            return Ok(false);
        }
        Self::clear(session);
        laravel::event::dispatch(LeaveImpersonation {
            impersonator,
            impersonated,
        })
        .await?;
        Ok(true)
    }

    /// Forgets the impersonation: `clear`.
    pub fn clear(session: &Session) {
        session.forget(&config::current().session_key);
    }

    /// Where to go after taking: `getTakeRedirectTo`.
    #[must_use]
    pub fn take_redirect_to() -> String {
        config::current().take_redirect_to
    }

    /// Where to go after leaving: `getLeaveRedirectTo`. A page saved under
    /// [`LEAVE_REDIRECT_TO_KEY`] wins, once.
    #[must_use]
    pub fn leave_redirect_to(session: &Session) -> String {
        session
            .pull::<String>(LEAVE_REDIRECT_TO_KEY)
            .unwrap_or_else(|| config::current().leave_redirect_to)
    }
}
