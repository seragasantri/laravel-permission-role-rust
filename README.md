# laravel-permission-role-rust

Roles and permissions for [Laravel for Rust](https://github.com/laravel/rust-framework) applications.

- Roles, permissions, and the links between them are stored in five database tables.
- Any model can hold roles and permissions through the `HasRoles` trait.
- Role and permission checks for policies, handlers, and Inertia shared props.
- Route middleware: `role`, `permission`, `role_or_permission`.
- Query conditions: `User::with_role("admin")`, `User::with_permission("posts.edit")`.
- An optional super-admin role that passes every permission check.
- Each model's roles and permissions are cached and forgotten automatically after changes.
- `laravel permission:*` console commands.

Requires `laravel-rust` 0.1.4.

## Installation

Add the crate. It's imported as `laravel_permission`:

```toml
[dependencies]
laravel-permission-role-rust = "0.1"
```

The package uses whichever database driver your application enables on `laravel-rust`, so you don't need to enable any of its features. Its `mysql`, `postgres`, and `sqlite` features exist only so the crate can build on its own.

Register the service provider in `src/app.rs`:

```rust
use laravel_permission::PermissionServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(PermissionServiceProvider);
    })
```

Implement `HasRoles` for your user model. Every method has a default, so an empty impl is enough:

```rust
use laravel_permission::HasRoles;

impl HasRoles for User {}
```

Run the migrations, which create `permissions`, `roles`, `role_has_permissions`, `model_has_roles`, and `model_has_permissions`:

```shell
laravel migrate
```

## Roles and permissions

```rust
use laravel_permission::{Permission, Role};

let writer = Role::find_or_create("writer").await?;
Permission::find_or_create("posts.edit").await?;

writer.give_permission_to("posts.edit").await?;
writer.revoke_permission_to("posts.edit").await?;
writer.sync_permissions(["posts.create", "posts.edit"]).await?;
writer.has_permission_to("posts.edit").await?;
writer.permission_names().await?;

let role = Role::named("writer").await?; // Fails with `RoleDoesNotExist`.
let role = Role::find_by_name("writer").await?; // `Option<Role>`.
```

`Role` and `Permission` are ordinary models, so `Role::query()`, `update!`, and `role.delete()` work as usual. Deleting a role or permission also removes its assignments.

## Assigning roles and permissions

Methods that take names accept a `&str`, a `String`, a `&Role` or `&Permission`, or an array, `Vec`, or slice of them:

```rust
user.assign_role("writer").await?;
user.assign_role(["writer", "editor"]).await?;
user.remove_role("writer").await?;
user.sync_roles(["editor"]).await?;

user.give_permission_to("posts.publish").await?;
user.revoke_permission_to("posts.publish").await?;
user.sync_permissions(["posts.publish"]).await?;

// Remove everything, such as when the model is deleted.
user.forget_roles_and_permissions().await?;
```

Assigning or giving a name that doesn't exist fails with `RoleDoesNotExist` or `PermissionDoesNotExist`. Removing a name the model doesn't have does nothing.

## Checking roles and permissions

```rust
user.has_role("writer").await?;
user.has_any_role(["writer", "editor"]).await?;
user.has_all_roles(["writer", "editor"]).await?;
user.role_names().await?;

user.has_permission_to("posts.edit").await?;     // Directly or through a role.
user.has_direct_permission("posts.edit").await?; // Directly only.
user.has_any_permission(["posts.edit", "posts.delete"]).await?;
user.has_all_permissions(["posts.edit", "posts.delete"]).await?;
user.permission_names().await?;
```

A permission that doesn't exist is reported as missing rather than returning an error.

When you check several things in one place, load everything once with `grants`:

```rust
let grants = user.grants().await?;

if grants.has_role("admin") || grants.has_permission_to("posts.edit") {
    // ...
}
```

### In policies

Policy methods may be async, so they can check permissions:

```rust
#[policy]
impl PostPolicy {
    pub async fn update(user: &User, _post: &Post) -> laravel::Result<bool> {
        user.has_permission_to("posts.edit").await
    }
}
```

### In Inertia shared props

Share the logged-in user's grants so pages can show or hide links:

```rust
let user: Option<User> = request.user().await?;
let grants = match &user {
    Some(user) => user.grants().await?,
    None => Grants::default(),
};

Ok(props! {
    auth => json!({ "user": user, "roles": grants.roles, "permissions": grants.permissions }),
})
```

```tsx
{auth.permissions.includes('users.view') && <Link href="/users">Users</Link>}
```

## Middleware

```rust
use laravel_permission::middleware::{permission, role, role_or_permission};

route.get("/admin", admin::show).middleware(role::<User>("admin"));
route.post("/posts", posts::store).middleware(permission::<User>(["posts.create"]));
route.get("/reports", reports::index).middleware(role_or_permission::<User>(["auditor", "reports.view"]));
```

Each middleware lets the request through when the user has any of the names. Users without them get a `403`. Attach the middleware after `Authenticate`, because a guest who reaches it also gets a `403` rather than a redirect to the login page.

## Querying models

```rust
let admins = User::query().filter(User::with_role("admin")).get().await?;
let editors = User::query().filter(User::with_permission("posts.edit")).get().await?;
```

To list models together with their role names without a query per model:

```rust
let names = User::role_names_of(&users).await?; // HashMap<user key, Vec<String>>
```

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `PERMISSION_SUPER_ADMIN_ROLE` | unset | Holders of this role pass every `has_permission_to` check |
| `PERMISSION_CACHE_TTL` | `86400` | Seconds to cache each model's roles and permissions. `0` turns the cache off |

## Cache

The package's own writes and every `Role` or `Permission` update or delete forget the cache once the transaction commits. If you change the tables some other way, such as with raw SQL, forget it yourself:

```rust
laravel_permission::forget_cached_permissions().await?;
```

```shell
laravel permission:cache-reset
```

## Deleting models

Assignments are stored by morph name and key, not as a foreign key to your table. Remove them when a model is deleted, for example with a listener:

```rust
#[listener]
pub async fn forget_deleted_user_roles(event: Event<Deleted<User>>) -> laravel::Result<()> {
    event.model.forget_roles_and_permissions().await
}
```

## Console commands

```shell
laravel permission:create-role writer posts.create posts.edit   # Creates missing permissions too.
laravel permission:create-permission posts.publish
laravel permission:show
laravel permission:cache-reset
```

## Limitations

- There are no guard names. Roles and permissions are shared by every guard.
- Teams and wildcard permissions aren't supported.

## Testing

The package's tests run against an in-memory SQLite database:

```shell
cargo test
```

## License

MIT
