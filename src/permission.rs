use laravel::model::{BelongsToMany, create, model};
use laravel::time::Timestamp;

use crate::{PermissionDoesNotExist, Role};

#[model]
pub struct Permission {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "role_has_permissions",
        foreign_join_key = "permission_id",
        related_join_key = "role_id"
    )]
    pub roles: BelongsToMany<Role>,
}

impl Permission {
    pub async fn find_by_name(name: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::name.eq(name)).first().await
    }

    /// The permission named `name`, or a [`PermissionDoesNotExist`] error.
    pub async fn named(name: &str) -> laravel::Result<Self> {
        Ok(Self::find_by_name(name)
            .await?
            .ok_or_else(|| PermissionDoesNotExist(name.to_owned()))?)
    }

    pub async fn find_or_create(name: &str) -> laravel::Result<Self> {
        Self::first_or_create(Self::name.eq(name), create!(Permission { name })).await
    }

    /// The ids of the permissions named `names`, or a [`PermissionDoesNotExist`] error for the
    /// first missing one.
    pub(crate) async fn ids_for(names: &[String]) -> laravel::Result<Vec<i64>> {
        let permissions = Self::query().filter(Self::name.is_in(names)).get().await?;

        if let Some(missing) = names
            .iter()
            .find(|name| !permissions.iter().any(|permission| &permission.name == *name))
        {
            return Err(PermissionDoesNotExist(missing.clone()).into());
        }

        Ok(permissions.iter().map(|permission| permission.id).collect())
    }
}

impl AsRef<str> for Permission {
    fn as_ref(&self) -> &str {
        &self.name
    }
}
