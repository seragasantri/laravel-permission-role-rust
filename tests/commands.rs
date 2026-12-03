mod common;

use laravel::testing::prelude::*;
use laravel_permission::{Permission, Role};

#[laravel::test(app = common::create)]
async fn create_role_creates_the_role_and_its_permissions(app: Application) -> laravel::Result<()> {
    app.command("permission:create-role writer posts.create posts.edit")
        .await
        .assert_successful()
        .assert_error_output_contains("Role `writer` is ready.");

    let writer = Role::named("writer").await?;

    assert_eq!(writer.permission_names().await?, ["posts.create", "posts.edit"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn create_permission_creates_the_permission(app: Application) -> laravel::Result<()> {
    app.command("permission:create-permission posts.publish")
        .await
        .assert_successful();

    Permission::named("posts.publish").await?;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn show_lists_each_role_with_its_permissions(app: Application) -> laravel::Result<()> {
    let writer = Role::find_or_create("writer").await?;
    Permission::find_or_create("posts.create").await?;
    writer.give_permission_to("posts.create").await?;

    app.command("permission:show")
        .await
        .assert_successful()
        .assert_output_contains("writer")
        .assert_output_contains("posts.create");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn cache_reset_flushes_the_cache(app: Application) {
    app.command("permission:cache-reset")
        .await
        .assert_successful()
        .assert_error_output_contains("Permission cache flushed.");
}
