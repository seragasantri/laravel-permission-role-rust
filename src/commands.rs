use std::borrow::Borrow;

use laravel::console::{Console, command};

use crate::{Permission, Role, forget_cached_permissions};

/// Create a role, giving it permissions and creating any that don't exist yet.
#[command("permission:create-role")]
pub async fn create_role(
    /// The role's name.
    name: String,
    /// Permissions to give the role.
    permissions: Vec<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let role = Role::find_or_create(&name).await?;

    for permission in &permissions {
        Permission::find_or_create(permission).await?;
    }

    role.give_permission_to(&permissions).await?;

    console.success(format!("Role `{name}` is ready."));

    Ok(())
}

/// Create a permission.
#[command("permission:create-permission")]
pub async fn create_permission(
    /// The permission's name.
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    Permission::find_or_create(&name).await?;

    console.success(format!("Permission `{name}` is ready."));

    Ok(())
}

/// Show which permissions each role has.
#[command("permission:show")]
pub async fn show(console: &mut Console) -> laravel::Result<()> {
    let roles = Role::query().with(Role::permissions).order_by(Role::name).get().await?;
    let permissions = Permission::query()
        .order_by(Permission::name)
        .pluck(Permission::name)
        .await?;

    if roles.is_empty() && permissions.is_empty() {
        console.info("There are no roles or permissions yet.");

        return Ok(());
    }

    console.table(
        ["Role", "Permissions"],
        roles.iter().map(|role| {
            let mut granted: Vec<&str> = role
                .permissions
                .iter()
                .map(|permission| permission.name.as_str())
                .collect();
            granted.sort_unstable();

            [role.name.clone(), list(&granted)]
        }),
    );

    console.line(format!("All permissions: {}", list(&permissions)));

    Ok(())
}

/// Forget every cached role and permission.
#[command("permission:cache-reset")]
pub async fn cache_reset(console: &mut Console) -> laravel::Result<()> {
    forget_cached_permissions().await?;

    console.success("Permission cache flushed.");

    Ok(())
}

fn list<S: Borrow<str>>(names: &[S]) -> String {
    if names.is_empty() {
        return "-".to_owned();
    }

    names.join(", ")
}
