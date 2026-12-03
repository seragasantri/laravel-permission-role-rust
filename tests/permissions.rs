mod common;

use common::{User, user};
use laravel::testing::prelude::*;
use laravel_permission::{HasRoles, Permission, Role};

#[laravel::test(app = common::create)]
async fn permissions_come_through_roles(_app: Application) -> laravel::Result<()> {
    let editor = Role::find_or_create("editor").await?;
    Permission::find_or_create("posts.edit").await?;
    Permission::find_or_create("posts.delete").await?;
    let taylor = user("Taylor").await?;

    editor.give_permission_to("posts.edit").await?;
    taylor.assign_role("editor").await?;

    assert!(taylor.has_permission_to("posts.edit").await?);
    assert!(!taylor.has_permission_to("posts.delete").await?);
    assert!(!taylor.has_direct_permission("posts.edit").await?);
    assert!(editor.has_permission_to("posts.edit").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn permissions_can_be_given_directly(_app: Application) -> laravel::Result<()> {
    for name in ["posts.create", "posts.edit", "posts.delete"] {
        Permission::find_or_create(name).await?;
    }
    let taylor = user("Taylor").await?;

    taylor.give_permission_to(["posts.create", "posts.edit"]).await?;
    assert!(taylor.has_direct_permission("posts.create").await?);
    assert!(taylor.has_all_permissions(["posts.create", "posts.edit"]).await?);
    assert!(taylor.has_any_permission(["posts.delete", "posts.edit"]).await?);

    taylor.revoke_permission_to("posts.create").await?;
    assert!(!taylor.has_permission_to("posts.create").await?);

    taylor.sync_permissions(["posts.delete"]).await?;
    assert_eq!(taylor.permission_names().await?, ["posts.delete"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn unknown_permissions_are_denied_and_cannot_be_given(_app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor").await?;

    assert!(!taylor.has_permission_to("ghost").await?);

    let error = taylor.give_permission_to("ghost").await.unwrap_err();

    assert!(error.to_string().contains("There is no permission named `ghost`."));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn role_permissions_can_be_revoked_and_synced(_app: Application) -> laravel::Result<()> {
    let editor = Role::find_or_create("editor").await?;
    for name in ["posts.create", "posts.edit", "posts.delete"] {
        Permission::find_or_create(name).await?;
    }
    let taylor = user("Taylor").await?;
    taylor.assign_role("editor").await?;

    editor.give_permission_to(["posts.create", "posts.edit"]).await?;
    assert!(taylor.has_permission_to("posts.edit").await?);

    editor.revoke_permission_to("posts.edit").await?;
    assert!(!taylor.has_permission_to("posts.edit").await?);

    editor.sync_permissions(["posts.delete"]).await?;
    assert_eq!(editor.permission_names().await?, ["posts.delete"]);
    assert_eq!(taylor.permission_names().await?, ["posts.delete"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn renaming_a_permission_updates_cached_checks(_app: Application) -> laravel::Result<()> {
    let mut permission = Permission::find_or_create("posts.edit").await?;
    let taylor = user("Taylor").await?;
    taylor.give_permission_to("posts.edit").await?;
    assert!(taylor.has_permission_to("posts.edit").await?);

    laravel::model::update!(permission { name: "articles.edit" }).await?;

    assert!(!taylor.has_permission_to("posts.edit").await?);
    assert!(taylor.has_permission_to("articles.edit").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn models_can_be_queried_by_permission(_app: Application) -> laravel::Result<()> {
    let editor = Role::find_or_create("editor").await?;
    Permission::find_or_create("posts.edit").await?;
    editor.give_permission_to("posts.edit").await?;
    let taylor = user("Taylor").await?;
    let abigail = user("Abigail").await?;
    user("Jess").await?;

    taylor.assign_role("editor").await?;
    abigail.give_permission_to("posts.edit").await?;

    let mut ids: Vec<i64> = User::query()
        .filter(User::with_permission("posts.edit"))
        .pluck(User::id)
        .await?;
    ids.sort();

    assert_eq!(ids, [taylor.id, abigail.id]);

    Ok(())
}

#[laravel::test(app = common::create_with_super_admin)]
async fn the_super_admin_role_passes_every_permission_check(_app: Application) -> laravel::Result<()> {
    Role::find_or_create("super-admin").await?;
    let taylor = user("Taylor").await?;

    assert!(!taylor.has_permission_to("anything").await?);

    taylor.assign_role("super-admin").await?;

    assert!(taylor.has_permission_to("anything").await?);
    assert!(taylor.grants().await?.super_admin);

    Ok(())
}
