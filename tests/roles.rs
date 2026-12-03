mod common;

use common::{User, user};
use laravel::testing::prelude::*;
use laravel_permission::{HasRoles, Role};

#[laravel::test(app = common::create)]
async fn roles_can_be_assigned_and_checked(_app: Application) -> laravel::Result<()> {
    Role::find_or_create("admin").await?;
    Role::find_or_create("editor").await?;
    let taylor = user("Taylor").await?;

    taylor.assign_role("admin").await?;

    assert!(taylor.has_role("admin").await?);
    assert!(!taylor.has_role("editor").await?);
    assert!(taylor.has_any_role(["editor", "admin"]).await?);
    assert!(!taylor.has_all_roles(["editor", "admin"]).await?);
    assert_eq!(taylor.role_names().await?, ["admin"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn assigning_a_role_twice_keeps_one_assignment(app: Application) -> laravel::Result<()> {
    let admin = Role::find_or_create("admin").await?;
    let taylor = user("Taylor").await?;

    taylor.assign_role(&admin).await?;
    taylor.assign_role(["admin", "admin"]).await?;

    app.assert_database_count("model_has_roles", 1).await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn assigning_an_unknown_role_fails(_app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor").await?;

    let error = taylor.assign_role("ghost").await.unwrap_err();

    assert!(error.to_string().contains("There is no role named `ghost`."));
    assert!(!taylor.has_role("ghost").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn roles_can_be_removed_and_synced(_app: Application) -> laravel::Result<()> {
    for name in ["admin", "editor", "writer"] {
        Role::find_or_create(name).await?;
    }
    let taylor = user("Taylor").await?;

    taylor.assign_role(["admin", "editor"]).await?;
    taylor.remove_role("admin").await?;
    assert_eq!(taylor.role_names().await?, ["editor"]);

    taylor.sync_roles(["writer", "admin"]).await?;
    assert_eq!(taylor.role_names().await?, ["admin", "writer"]);

    taylor.sync_roles(Vec::<String>::new()).await?;
    assert!(taylor.role_names().await?.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn roles_belong_to_one_model_only(_app: Application) -> laravel::Result<()> {
    Role::find_or_create("admin").await?;
    let taylor = user("Taylor").await?;
    let abigail = user("Abigail").await?;

    taylor.assign_role("admin").await?;

    assert!(!abigail.has_role("admin").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn models_can_be_queried_by_role(_app: Application) -> laravel::Result<()> {
    Role::find_or_create("admin").await?;
    Role::find_or_create("editor").await?;
    let taylor = user("Taylor").await?;
    let abigail = user("Abigail").await?;
    user("Jess").await?;

    taylor.assign_role("admin").await?;
    abigail.assign_role("editor").await?;

    let admins = User::query().filter(User::with_role("admin")).get().await?;
    let staff = User::query().filter(User::with_role(["admin", "editor"])).get().await?;

    assert_eq!(admins.iter().map(|user| user.id).collect::<Vec<_>>(), [taylor.id]);
    assert_eq!(staff.len(), 2);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn role_names_can_be_loaded_for_many_models(_app: Application) -> laravel::Result<()> {
    Role::find_or_create("admin").await?;
    Role::find_or_create("editor").await?;
    let taylor = user("Taylor").await?;
    let abigail = user("Abigail").await?;

    taylor.assign_role(["editor", "admin"]).await?;

    let names = User::role_names_of(&[taylor.clone(), abigail.clone()]).await?;

    assert_eq!(names[&taylor.id], ["admin", "editor"]);
    assert!(names[&abigail.id].is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deleting_a_role_takes_it_away(_app: Application) -> laravel::Result<()> {
    let admin = Role::find_or_create("admin").await?;
    let taylor = user("Taylor").await?;

    taylor.assign_role("admin").await?;
    assert!(taylor.has_role("admin").await?);

    admin.delete().await?;

    assert!(!taylor.has_role("admin").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn forgetting_roles_and_permissions_clears_the_model(app: Application) -> laravel::Result<()> {
    Role::find_or_create("admin").await?;
    laravel_permission::Permission::find_or_create("posts.edit").await?;
    let taylor = user("Taylor").await?;

    taylor.assign_role("admin").await?;
    taylor.give_permission_to("posts.edit").await?;
    taylor.forget_roles_and_permissions().await?;

    app.assert_database_empty("model_has_roles").await;
    app.assert_database_empty("model_has_permissions").await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn roles_are_cached_until_the_cache_is_forgotten(_app: Application) -> laravel::Result<()> {
    let admin = Role::find_or_create("admin").await?;
    let taylor = user("Taylor").await?;
    assert!(!taylor.has_role("admin").await?);

    laravel::db::table("model_has_roles")
        .insert(laravel::db::values! { role_id: admin.id, model_type: "user", model_id: taylor.id })
        .await?;
    assert!(!taylor.has_role("admin").await?);

    laravel_permission::forget_cached_permissions().await?;
    assert!(taylor.has_role("admin").await?);

    Ok(())
}
