#![allow(dead_code)]

use laravel::auth::{Authenticatable, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{self, create};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel_permission::{HasRoles, PermissionServiceProvider};

#[laravel::model::model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl HasRoles for User {}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
        .with_providers(|providers| {
            providers.add(PermissionServiceProvider);
        })
        .with_migrations(laravel::db::migrations!("tests/database/migrations"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

pub fn create_with_super_admin() -> Application {
    configure()
        .with_env("PERMISSION_SUPER_ADMIN_ROLE", "super-admin")
        .create()
}

pub async fn user(name: &str) -> laravel::Result<User> {
    create!(User {
        name,
        email: format!("{}@example.com", name.to_lowercase()),
        password: "password",
    })
    .await
}
