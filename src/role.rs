use laravel::model::{BelongsToMany, create, model};
use laravel::time::Timestamp;

use crate::{IntoNames, Permission, RoleDoesNotExist, forget_cached_permissions};

#[model]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "role_has_permissions",
        foreign_join_key = "role_id",
        related_join_key = "permission_id"
    )]
    pub permissions: BelongsToMany<Permission>,
}

impl Role {
    pub async fn find_by_name(name: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::name.eq(name)).first().await
    }

    /// The role named `name`, or a [`RoleDoesNotExist`] error.
    pub async fn named(name: &str) -> laravel::Result<Self> {
        Ok(Self::find_by_name(name)
            .await?
            .ok_or_else(|| RoleDoesNotExist(name.to_owned()))?)
    }

    pub async fn find_or_create(name: &str) -> laravel::Result<Self> {
        Self::first_or_create(Self::name.eq(name), create!(Role { name })).await
    }

    /// Give the role permissions it doesn't have yet. Every permission must exist.
    pub async fn give_permission_to(&self, permissions: impl IntoNames) -> laravel::Result<()> {
        let ids = Permission::ids_for(&permissions.into_names()).await?;
        let current = self.permission_ids().await?;
        let missing: Vec<i64> = ids.into_iter().filter(|id| !current.contains(id)).collect();

        if !missing.is_empty() {
            self.permissions().attach(missing).await?;
            forget_cached_permissions().await?;
        }

        Ok(())
    }

    /// Take permissions away from the role. Names it doesn't have are ignored.
    pub async fn revoke_permission_to(&self, permissions: impl IntoNames) -> laravel::Result<()> {
        let ids = Permission::query()
            .filter(Permission::name.is_in(permissions.into_names()))
            .pluck(Permission::id)
            .await?;

        if !ids.is_empty() && self.permissions().detach(ids).await? > 0 {
            forget_cached_permissions().await?;
        }

        Ok(())
    }

    /// Give the role exactly these permissions. Every permission must exist.
    pub async fn sync_permissions(&self, permissions: impl IntoNames) -> laravel::Result<()> {
        let ids = Permission::ids_for(&permissions.into_names()).await?;

        self.permissions().sync(ids).await?;

        forget_cached_permissions().await
    }

    pub async fn has_permission_to(&self, permission: &str) -> laravel::Result<bool> {
        self.permissions()
            .query()
            .filter(Permission::name.eq(permission))
            .exists()
            .await
    }

    pub async fn permission_names(&self) -> laravel::Result<Vec<String>> {
        self.permissions()
            .query()
            .order_by(Permission::name)
            .pluck(Permission::name)
            .await
    }

    async fn permission_ids(&self) -> laravel::Result<Vec<i64>> {
        self.permissions().query().pluck(Permission::id).await
    }

    /// The ids of the roles named `names`, or a [`RoleDoesNotExist`] error for the first missing one.
    pub(crate) async fn ids_for(names: &[String]) -> laravel::Result<Vec<i64>> {
        let roles = Self::query().filter(Self::name.is_in(names)).get().await?;

        if let Some(missing) = names.iter().find(|name| !roles.iter().any(|role| &role.name == *name)) {
            return Err(RoleDoesNotExist(missing.clone()).into());
        }

        Ok(roles.iter().map(|role| role.id).collect())
    }
}

impl AsRef<str> for Role {
    fn as_ref(&self) -> &str {
        &self.name
    }
}
