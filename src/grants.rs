use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::IntoNames;

/// Everything a model was granted, loaded at once. [`HasRoles::grants`](crate::HasRoles::grants)
/// returns it, so a request that checks several roles or permissions only reads them once.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grants {
    pub roles: BTreeSet<String>,
    /// Permissions given to the model itself, not through a role.
    pub direct_permissions: BTreeSet<String>,
    /// Every permission, direct or through a role.
    pub permissions: BTreeSet<String>,
    /// Whether the model holds the configured super-admin role. It's worked out after loading, so
    /// a cached copy never keeps an old answer.
    #[serde(skip_deserializing)]
    pub super_admin: bool,
}

impl Grants {
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(role)
    }

    pub fn has_any_role(&self, roles: impl IntoNames) -> bool {
        roles.into_names().iter().any(|role| self.has_role(role))
    }

    pub fn has_all_roles(&self, roles: impl IntoNames) -> bool {
        roles.into_names().iter().all(|role| self.has_role(role))
    }

    /// Whether the model has the permission directly or through a role, or is a super-admin.
    pub fn has_permission_to(&self, permission: &str) -> bool {
        self.super_admin || self.permissions.contains(permission)
    }

    pub fn has_direct_permission(&self, permission: &str) -> bool {
        self.direct_permissions.contains(permission)
    }

    pub fn has_any_permission(&self, permissions: impl IntoNames) -> bool {
        permissions
            .into_names()
            .iter()
            .any(|permission| self.has_permission_to(permission))
    }

    pub fn has_all_permissions(&self, permissions: impl IntoNames) -> bool {
        permissions
            .into_names()
            .iter()
            .all(|permission| self.has_permission_to(permission))
    }
}
