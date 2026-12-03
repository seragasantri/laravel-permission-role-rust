//! Roles and permissions for Laravel for Rust.
//!
//! Register [`PermissionServiceProvider`] in `src/app.rs`, implement [`HasRoles`] for your user
//! model, and run `laravel migrate`:
//!
//! ```ignore
//! impl laravel_permission::HasRoles for User {}
//!
//! user.assign_role("writer").await?;
//! user.give_permission_to(["posts.publish"]).await?;
//!
//! if user.has_permission_to("posts.publish").await? {
//!     // ...
//! }
//! ```

mod cache;
mod commands;
mod error;
mod grants;
mod has_roles;
pub mod middleware;
mod names;
mod permission;
mod role;

use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::time::ExactDuration;

pub use cache::forget_cached_permissions;
pub use error::{PermissionDoesNotExist, RoleDoesNotExist};
pub use grants::Grants;
pub use has_roles::HasRoles;
pub use names::IntoNames;
pub use permission::Permission;
pub use role::Role;

pub struct PermissionServiceProvider;

impl ServiceProvider for PermissionServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(laravel::db::migrations!("database/migrations"));
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}

#[derive(Clone, Debug, Section)]
pub struct PermissionConfig {
    /// Holders of this role pass every permission check, like a `Gate::before` super-admin.
    #[env("PERMISSION_SUPER_ADMIN_ROLE")]
    pub super_admin_role: Option<String>,

    /// How long each model's roles and permissions stay cached. Zero turns the cache off.
    #[env("PERMISSION_CACHE_TTL", seconds, default = 86400)]
    pub cache_ttl: ExactDuration,
}
