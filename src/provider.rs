//! The service provider: `ImpersonateServiceProvider`.

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// Registers the [`ImpersonateConfig`](crate::ImpersonateConfig) section:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_impersonate::ImpersonateServiceProvider);
///     })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ImpersonateServiceProvider;

impl ServiceProvider for ImpersonateServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
