//! Route middleware that checks the logged-in user's roles and permissions.
//!
//! ```ignore
//! use laravel_permission::middleware::{permission, role};
//!
//! route.get("/admin", admin::show).middleware(role::<User>("admin"));
//! route.post("/posts", posts::store).middleware(permission::<User>(["posts.create"]));
//! ```
//!
//! Attach them after `Authenticate`. A guest who still reaches one gets a `403`.

use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::http::{Middleware, Next, Request, Response};

use crate::{Grants, HasRoles, IntoNames};

/// Let through users with any of the roles.
pub fn role<U>(roles: impl IntoNames) -> Require<U> {
    Require::new(Check::Role, roles)
}

/// Let through users with any of the permissions, directly or through a role.
pub fn permission<U>(permissions: impl IntoNames) -> Require<U> {
    Require::new(Check::Permission, permissions)
}

/// Let through users with any of the names as a role or as a permission.
pub fn role_or_permission<U>(names: impl IntoNames) -> Require<U> {
    Require::new(Check::RoleOrPermission, names)
}

pub struct Require<U> {
    check: Check,
    names: Vec<String>,
    user: PhantomData<fn() -> U>,
}

#[derive(Clone, Copy)]
enum Check {
    Role,
    Permission,
    RoleOrPermission,
}

impl<U> Require<U> {
    fn new(check: Check, names: impl IntoNames) -> Self {
        Self {
            check,
            names: names.into_names(),
            user: PhantomData,
        }
    }

    fn allows(&self, grants: &Grants) -> bool {
        match self.check {
            Check::Role => grants.has_any_role(&self.names),
            Check::Permission => grants.has_any_permission(&self.names),
            Check::RoleOrPermission => grants.has_any_role(&self.names) || grants.has_any_permission(&self.names),
        }
    }
}

impl<U: HasRoles + Authenticatable> Middleware for Require<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<U>().await? else {
            return Err(laravel::abort_with(403, "User is not logged in."));
        };

        if !self.allows(&user.grants().await?) {
            return Err(laravel::abort_with(
                403,
                "User does not have the right roles or permissions.",
            ));
        }

        Ok(next.run(request).await)
    }
}
