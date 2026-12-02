//! Impersonate users in your Laravel Rust application: a port of
//! [404labfr/laravel-impersonate](https://github.com/404labfr/laravel-impersonate). See the
//! [README](https://github.com/rivervo/laravel-impersonate) for the guide.

mod config;
mod http;
mod impersonate;
mod provider;

pub use crate::config::ImpersonateConfig;
pub use crate::http::{leave, protect_from_impersonation, routes, take};
pub use crate::impersonate::{
    Impersonate, ImpersonateManager, LEAVE_REDIRECT_TO_KEY, LeaveImpersonation, TakeImpersonation,
};
pub use crate::provider::ImpersonateServiceProvider;
