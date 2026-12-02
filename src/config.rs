//! The package's settings: `config/laravel-impersonate.php`.

use laravel::config::Section;

/// The package's settings: `config/laravel-impersonate.php`, with the same defaults.
#[derive(Debug, Clone, Section)]
pub struct ImpersonateConfig {
    /// The session key of the impersonator's key: `session_key`.
    #[section(default = "impersonated_by".to_owned())]
    pub session_key: String,

    /// Where to go after taking an impersonation: `take_redirect_to`. `back` goes back.
    #[section(default = "/".to_owned())]
    pub take_redirect_to: String,

    /// Where to go after leaving an impersonation: `leave_redirect_to`. `back` goes back.
    #[section(default = "/".to_owned())]
    pub leave_redirect_to: String,
}

/// The application's settings, or the defaults outside an application.
pub(crate) fn current() -> ImpersonateConfig {
    if laravel::context::Context::current().is_none() {
        return ImpersonateConfig::default();
    }

    laravel::config()
        .get::<ImpersonateConfig>()
        .cloned()
        .unwrap_or_default()
}
