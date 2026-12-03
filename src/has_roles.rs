use std::collections::{BTreeSet, HashMap};
use std::future::Future;

use laravel::db::{self, Condition, Values, col};
use laravel::model::Model;

use crate::{Grants, IntoNames, Permission, PermissionConfig, Role, cache, forget_cached_permissions};

/// Roles and permissions for a model, usually your `User`. Every method has a default, so an
/// empty impl is enough:
///
/// ```ignore
/// impl laravel_permission::HasRoles for User {}
/// ```
///
/// Assignments are stored by the model's morph name and key, so any model may have roles.
pub trait HasRoles: Model {
    /// Assign roles the model doesn't have yet. Every role must exist.
    fn assign_role(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let names = roles.into_names();

        async move { Pivot::Roles.attach(self, Role::ids_for(&names).await?).await }
    }

    /// Remove roles from the model. Names it doesn't have are ignored.
    fn remove_role(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let names = roles.into_names();

        async move {
            let ids = Role::query().filter(Role::name.is_in(names)).pluck(Role::id).await?;

            Pivot::Roles.detach(self, ids).await
        }
    }

    /// Give the model exactly these roles. Every role must exist.
    fn sync_roles(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let names = roles.into_names();

        async move { Pivot::Roles.sync(self, Role::ids_for(&names).await?).await }
    }

    /// Give the model permissions directly, rather than through a role. Every permission must exist.
    fn give_permission_to(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let names = permissions.into_names();

        async move {
            Pivot::Permissions
                .attach(self, Permission::ids_for(&names).await?)
                .await
        }
    }

    /// Take direct permissions away. Permissions the model has through a role stay.
    fn revoke_permission_to(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let names = permissions.into_names();

        async move {
            let ids = Permission::query()
                .filter(Permission::name.is_in(names))
                .pluck(Permission::id)
                .await?;

            Pivot::Permissions.detach(self, ids).await
        }
    }

    /// Give the model exactly these direct permissions. Every permission must exist.
    fn sync_permissions(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let names = permissions.into_names();

        async move { Pivot::Permissions.sync(self, Permission::ids_for(&names).await?).await }
    }

    /// Remove every role and direct permission, such as when the model is deleted.
    fn forget_roles_and_permissions(&self) -> impl Future<Output = laravel::Result<()>> + Send {
        async move {
            Pivot::Roles.sync(self, Vec::new()).await?;
            Pivot::Permissions.sync(self, Vec::new()).await
        }
    }

    /// Everything the model was granted, read once and cached.
    fn grants(&self) -> impl Future<Output = laravel::Result<Grants>> + Send {
        let key = Self::META.key.get(self).clone();

        async move {
            let mut grants =
                cache::remember(Self::META.morph, &key.to_string(), || load_grants::<Self>(key.clone())).await?;

            grants.super_admin = laravel::config()
                .section::<PermissionConfig>()
                .super_admin_role
                .as_deref()
                .is_some_and(|role| grants.has_role(role));

            Ok(grants)
        }
    }

    fn has_role(&self, role: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        async move { Ok(self.grants().await?.has_role(role)) }
    }

    fn has_any_role(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let names = roles.into_names();

        async move { Ok(self.grants().await?.has_any_role(names)) }
    }

    fn has_all_roles(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let names = roles.into_names();

        async move { Ok(self.grants().await?.has_all_roles(names)) }
    }

    /// Whether the model has the permission directly or through a role, or holds the super-admin
    /// role. Unknown permissions are `false`.
    fn has_permission_to(&self, permission: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        async move { Ok(self.grants().await?.has_permission_to(permission)) }
    }

    fn has_direct_permission(&self, permission: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        async move { Ok(self.grants().await?.has_direct_permission(permission)) }
    }

    fn has_any_permission(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let names = permissions.into_names();

        async move { Ok(self.grants().await?.has_any_permission(names)) }
    }

    fn has_all_permissions(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let names = permissions.into_names();

        async move { Ok(self.grants().await?.has_all_permissions(names)) }
    }

    fn role_names(&self) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        async move { Ok(self.grants().await?.roles.into_iter().collect()) }
    }

    /// Every permission name, direct or through a role.
    fn permission_names(&self) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        async move { Ok(self.grants().await?.permissions.into_iter().collect()) }
    }

    /// The role names of several models in one query, keyed by each model's key. Use it to list
    /// models with their roles without a query per model.
    fn role_names_of(models: &[Self]) -> impl Future<Output = laravel::Result<HashMap<Self::Key, Vec<String>>>> + Send {
        let keys: Vec<Self::Key> = models.iter().map(|model| Self::META.key.get(model).clone()).collect();

        async move {
            let mut names: HashMap<Self::Key, Vec<String>> = keys.iter().map(|key| (key.clone(), Vec::new())).collect();

            if keys.is_empty() {
                return Ok(names);
            }

            let rows: Vec<(Self::Key, String)> = db::table("model_has_roles")
                .join("roles", col("roles.id").eq(col("model_has_roles.role_id")))
                .filter(
                    col("model_has_roles.model_type").eq(Self::META.morph)
                        & col("model_has_roles.model_id").is_in(keys),
                )
                .select(["model_has_roles.model_id", "roles.name"])
                .order_by("roles.name")
                .get()
                .await?;

            for (key, name) in rows {
                names.entry(key).or_default().push(name);
            }

            Ok(names)
        }
    }

    /// A condition matching the models that have any of the roles, for `Model::query().filter(..)`.
    fn with_role(roles: impl IntoNames) -> Condition {
        let assigned = db::table("model_has_roles")
            .select(["model_has_roles.model_id"])
            .join("roles", col("roles.id").eq(col("model_has_roles.role_id")))
            .filter(
                col("model_has_roles.model_type").eq(Self::META.morph) & col("roles.name").is_in(roles.into_names()),
            );

        Self::META.key.is_in(assigned)
    }

    /// A condition matching the models that have any of the permissions, directly or through a
    /// role. The super-admin role isn't taken into account.
    fn with_permission(permissions: impl IntoNames) -> Condition {
        let names = permissions.into_names();

        let direct = db::table("model_has_permissions")
            .select(["model_has_permissions.model_id"])
            .join(
                "permissions",
                col("permissions.id").eq(col("model_has_permissions.permission_id")),
            )
            .filter(
                col("model_has_permissions.model_type").eq(Self::META.morph)
                    & col("permissions.name").is_in(names.clone()),
            );

        let through_roles = db::table("model_has_roles")
            .select(["model_has_roles.model_id"])
            .join(
                "role_has_permissions",
                col("role_has_permissions.role_id").eq(col("model_has_roles.role_id")),
            )
            .join(
                "permissions",
                col("permissions.id").eq(col("role_has_permissions.permission_id")),
            )
            .filter(col("model_has_roles.model_type").eq(Self::META.morph) & col("permissions.name").is_in(names));

        Self::META.key.is_in(direct) | Self::META.key.is_in(through_roles)
    }
}

async fn load_grants<M: Model>(key: M::Key) -> laravel::Result<Grants> {
    let roles: Vec<String> = db::table("roles")
        .join("model_has_roles", col("model_has_roles.role_id").eq(col("roles.id")))
        .filter(Pivot::Roles.owned_by::<M>(key.clone()))
        .pluck("roles.name")
        .await?;

    let direct_permissions: Vec<String> = db::table("permissions")
        .join(
            "model_has_permissions",
            col("model_has_permissions.permission_id").eq(col("permissions.id")),
        )
        .filter(Pivot::Permissions.owned_by::<M>(key.clone()))
        .pluck("permissions.name")
        .await?;

    let role_permissions: Vec<String> = db::table("permissions")
        .join(
            "role_has_permissions",
            col("role_has_permissions.permission_id").eq(col("permissions.id")),
        )
        .join(
            "model_has_roles",
            col("model_has_roles.role_id").eq(col("role_has_permissions.role_id")),
        )
        .filter(Pivot::Roles.owned_by::<M>(key))
        .pluck("permissions.name")
        .await?;

    let direct_permissions: BTreeSet<String> = direct_permissions.into_iter().collect();
    let permissions = direct_permissions.iter().cloned().chain(role_permissions).collect();

    Ok(Grants {
        roles: roles.into_iter().collect(),
        direct_permissions,
        permissions,
        super_admin: false,
    })
}

/// A table linking models to roles or to permissions.
#[derive(Clone, Copy)]
enum Pivot {
    Roles,
    Permissions,
}

impl Pivot {
    fn table(self) -> &'static str {
        match self {
            Self::Roles => "model_has_roles",
            Self::Permissions => "model_has_permissions",
        }
    }

    fn foreign_key(self) -> &'static str {
        match self {
            Self::Roles => "role_id",
            Self::Permissions => "permission_id",
        }
    }

    fn owned_by<M: Model>(self, key: M::Key) -> Condition {
        let table = self.table();

        col(format!("{table}.model_type")).eq(M::META.morph) & col(format!("{table}.model_id")).eq(key)
    }

    fn row<M: Model>(self, model: &M, id: i64) -> Values {
        Values::new()
            .set(self.foreign_key(), id)
            .set("model_type", M::META.morph)
            .set("model_id", M::META.key.get(model).clone())
    }

    async fn attach<M: Model>(self, model: &M, ids: Vec<i64>) -> laravel::Result<()> {
        let current: Vec<i64> = db::table(self.table())
            .filter(self.owned_by::<M>(M::META.key.get(model).clone()))
            .pluck(self.foreign_key())
            .await?;

        let rows: Vec<Values> = ids
            .into_iter()
            .filter(|id| !current.contains(id))
            .map(|id| self.row(model, id))
            .collect();

        if rows.is_empty() {
            return Ok(());
        }

        db::table(self.table()).insert(rows).await?;

        forget_cached_permissions().await
    }

    async fn detach<M: Model>(self, model: &M, ids: Vec<i64>) -> laravel::Result<()> {
        if ids.is_empty() {
            return Ok(());
        }

        let detached = db::table(self.table())
            .filter(self.owned_by::<M>(M::META.key.get(model).clone()) & col(self.foreign_key()).is_in(ids))
            .delete()
            .await?;

        if detached > 0 {
            forget_cached_permissions().await?;
        }

        Ok(())
    }

    async fn sync<M: Model>(self, model: &M, ids: Vec<i64>) -> laravel::Result<()> {
        let rows: Vec<Values> = ids.into_iter().map(|id| self.row(model, id)).collect();
        let owner = self.owned_by::<M>(M::META.key.get(model).clone());

        db::transaction(async |_| {
            db::table(self.table()).filter(owner).delete().await?;

            if !rows.is_empty() {
                db::table(self.table()).insert(rows).await?;
            }

            Ok(())
        })
        .await?;

        forget_cached_permissions().await
    }
}
