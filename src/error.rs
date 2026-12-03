#[derive(Debug, thiserror::Error)]
#[error("There is no role named `{0}`.")]
pub struct RoleDoesNotExist(pub String);

#[derive(Debug, thiserror::Error)]
#[error("There is no permission named `{0}`.")]
pub struct PermissionDoesNotExist(pub String);
