//! A port of the PHP package's `RoutesTest`, `ImpersonateManagerTest` and `MiddlewareProtectFromImpersonationTest`,
//! where they map.

use laravel::auth::{Auth, Authenticatable, Authenticated, RememberToken};
use laravel::event;
use laravel::hash::PasswordHash;
use laravel::model::{self, create, model};
use laravel::routing::Params;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel_impersonate::{
    Impersonate, ImpersonateServiceProvider, LeaveImpersonation, TakeImpersonation, protect_from_impersonation,
};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    pub is_admin: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Impersonate for User {
    fn can_impersonate(&self) -> bool {
        self.is_admin
    }

    fn can_be_impersonated(&self) -> bool {
        !self.is_admin
    }
}

async fn log_in(auth: Auth<User>, Params(id): Params<i64>) -> laravel::Result<&'static str> {
    let user = User::query().find_or_fail(id).await?;
    auth.login(&user).await?;
    Ok("logged in")
}

laravel::db::migrations!(fn migrations = "tests/database/migrations");

fn create_app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", "sqlite::memory:"), ("APP_URL", "http://localhost")])
        .with_providers(|providers| {
            providers.add(ImpersonateServiceProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/login/{id}", log_in);
                route.get("/me", async |user: Authenticated<User>| user.email.clone());
                route
                    .get("/protected", async || "protected")
                    .middleware(protect_from_impersonation);
                laravel_impersonate::routes::<User>(route);
            });
        })
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

async fn user(name: &str, is_admin: bool) -> User {
    create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "secret",
        is_admin,
    })
    .await
    .expect("a user")
}

#[laravel::test(app = create_app)]
async fn an_admin_can_take_and_leave_an_impersonation(app: Application) {
    let events = event::fake();
    let admin = user("admin", true).await;
    let other = user("user", false).await;

    let login = app.get(format!("/login/{}", admin.id)).await;
    login.assert_ok();

    let take = app
        .get(format!("/impersonate/take/{}", other.id))
        .with_cookies_from(&login)
        .await;
    take.assert_redirect_to("/");
    take.assert_session_has("impersonated_by", admin.id);

    app.get("/me")
        .with_cookies_from(&take)
        .await
        .assert_see("user@example.com");
    app.get("/protected").with_cookies_from(&take).await.assert_redirect();

    let leave = app.get("/impersonate/leave").with_cookies_from(&take).await;
    leave.assert_redirect_to("/");
    leave.assert_session_missing("impersonated_by");
    app.get("/me")
        .with_cookies_from(&leave)
        .await
        .assert_see("admin@example.com");
    app.get("/protected")
        .with_cookies_from(&leave)
        .await
        .assert_see("protected");

    events.assert_dispatched_times::<TakeImpersonation<User>>(1);
    events.assert_dispatched_times::<LeaveImpersonation<User>>(1);
    // The session guard fires `LoggedIn` on every login: the test's own login, taking and leaving.
    events.assert_dispatched_times::<laravel::auth::events::LoggedIn<User>>(3);
}

#[laravel::test(app = create_app)]
async fn a_user_cannot_impersonate_without_permission(app: Application) {
    let admin = user("admin", true).await;
    let other = user("user", false).await;

    let login = app.get(format!("/login/{}", other.id)).await;
    app.get(format!("/impersonate/take/{}", admin.id))
        .with_cookies_from(&login)
        .await
        .assert_forbidden();
}

#[laravel::test(app = create_app)]
async fn an_admin_cannot_impersonate_themselves_or_another_admin(app: Application) {
    let admin = user("admin", true).await;
    let admin2 = user("admin2", true).await;

    let login = app.get(format!("/login/{}", admin.id)).await;
    app.get(format!("/impersonate/take/{}", admin.id))
        .with_cookies_from(&login)
        .await
        .assert_forbidden();
    let take = app
        .get(format!("/impersonate/take/{}", admin2.id))
        .with_cookies_from(&login)
        .await;
    take.assert_redirect();
    take.assert_session_missing("impersonated_by");
}

#[laravel::test(app = create_app)]
async fn leaving_without_an_impersonation_is_forbidden(app: Application) {
    let admin = user("admin", true).await;
    let login = app.get(format!("/login/{}", admin.id)).await;
    app.get("/impersonate/leave")
        .with_cookies_from(&login)
        .await
        .assert_forbidden();
}

#[laravel::test(app = create_app)]
async fn taking_twice_is_forbidden_and_unknown_users_are_not_found(app: Application) {
    let admin = user("admin", true).await;
    let other = user("user", false).await;
    let login = app.get(format!("/login/{}", admin.id)).await;
    app.get("/impersonate/take/999")
        .with_cookies_from(&login)
        .await
        .assert_not_found();
    let take = app
        .get(format!("/impersonate/take/{}", other.id))
        .with_cookies_from(&login)
        .await;
    app.get(format!("/impersonate/take/{}", other.id))
        .with_cookies_from(&take)
        .await
        .assert_forbidden();
}
