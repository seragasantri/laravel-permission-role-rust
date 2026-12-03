use laravel::cache;
use laravel::db;
use laravel::event::{Event, listener};
use laravel::model::{Deleted, Updated};
use laravel::prelude::*;

use crate::{Grants, Permission, PermissionConfig, Role};

const VERSION_KEY: &str = "laravel-permission:version";

/// Forget every model's cached roles and permissions, once the current transaction commits.
///
/// The package's own writes call this for you. Call it after changing the tables some other way,
/// such as with raw SQL, or run `laravel permission:cache-reset`.
pub async fn forget_cached_permissions() -> laravel::Result<()> {
    // Bumping the version before the commit would let a concurrent read cache the old rows under it...
    db::after_commit(|| async { cache::put(VERSION_KEY, laravel::str::random(16), 30.days()).await }).await
}

pub(crate) async fn remember<F, Fut>(morph: &str, key: &str, load: F) -> laravel::Result<Grants>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = laravel::Result<Grants>>,
{
    let ttl = laravel::config().section::<PermissionConfig>().cache_ttl;

    if ttl.is_zero() {
        return load().await;
    }

    let version = version().await?;

    cache::remember(&format!("laravel-permission:{version}:{morph}:{key}"), ttl, load).await
}

async fn version() -> laravel::Result<String> {
    if let Some(version) = cache::get(VERSION_KEY).await? {
        return Ok(version);
    }

    cache::add(VERSION_KEY, laravel::str::random(16), 30.days()).await?;

    Ok(cache::get(VERSION_KEY).await?.unwrap_or_default())
}

#[listener]
pub async fn forget_after_role_update(_event: Event<Updated<Role>>) -> laravel::Result<()> {
    forget_cached_permissions().await
}

#[listener]
pub async fn forget_after_role_delete(_event: Event<Deleted<Role>>) -> laravel::Result<()> {
    forget_cached_permissions().await
}

#[listener]
pub async fn forget_after_permission_update(_event: Event<Updated<Permission>>) -> laravel::Result<()> {
    forget_cached_permissions().await
}

#[listener]
pub async fn forget_after_permission_delete(_event: Event<Deleted<Permission>>) -> laravel::Result<()> {
    forget_cached_permissions().await
}
