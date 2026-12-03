mod common;

use common::{User, user};
use laravel::Application as App;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_permission::middleware::{permission, role, role_or_permission};
use laravel_permission::{HasRoles, Permission, Role};

fn configure() -> ApplicationBuilder {
    common::configure().with_routing(|routing, _| {
        routing.web(|route| {
            route.get("/admin", async || "admin").middleware(role::<User>("admin"));
            route
                .get("/posts/edit", async || "edit")
                .middleware(permission::<User>(["posts.edit"]));
            route
                .get("/reports", async || "reports")
                .middleware(role_or_permission::<User>(["auditor", "reports.view"]));
        });
    })
}

fn create() -> App {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_role_middleware_needs_the_role(app: Application) -> laravel::Result<()> {
    Role::find_or_create("admin").await?;
    let taylor = user("Taylor").await?;
    let abigail = user("Abigail").await?;
    taylor.assign_role("admin").await?;

    app.get("/admin").acting_as(&taylor).await.assert_ok();
    app.get("/admin").acting_as(&abigail).await.assert_forbidden();
    app.get("/admin").await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = create)]
async fn the_permission_middleware_accepts_permissions_through_roles(app: Application) -> laravel::Result<()> {
    let editor = Role::find_or_create("editor").await?;
    Permission::find_or_create("posts.edit").await?;
    editor.give_permission_to("posts.edit").await?;
    let taylor = user("Taylor").await?;
    let abigail = user("Abigail").await?;
    taylor.assign_role("editor").await?;

    app.get("/posts/edit").acting_as(&taylor).await.assert_ok();
    app.get("/posts/edit").acting_as(&abigail).await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = create)]
async fn the_role_or_permission_middleware_accepts_either(app: Application) -> laravel::Result<()> {
    Role::find_or_create("auditor").await?;
    Permission::find_or_create("reports.view").await?;
    let taylor = user("Taylor").await?;
    let abigail = user("Abigail").await?;
    let jess = user("Jess").await?;
    taylor.assign_role("auditor").await?;
    abigail.give_permission_to("reports.view").await?;

    app.get("/reports").acting_as(&taylor).await.assert_ok();
    app.get("/reports").acting_as(&abigail).await.assert_ok();
    app.get("/reports").acting_as(&jess).await.assert_forbidden();

    Ok(())
}
