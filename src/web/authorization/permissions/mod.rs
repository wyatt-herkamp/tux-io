pub mod response;

use thiserror::Error;
use tux_io_lib::{
    auth::{HasPermissions, permissions::Permissions},
    database::{DBError, prelude::PgPool},
};

use crate::web::authorization::permissions::response::MissingPermission;

pub trait PermissionCheck {
    fn check_permissions<U: HasPermissions + Send + Sync>(
        user: &U,
        db: &PgPool,
    ) -> impl Future<Output = Result<(), PermissionCheckError>> + Send {
        async move {
            for permission in Self::permissions_required() {
                if !user.has_permission(*permission, db).await? {
                    return Err(MissingPermission::from(*permission).into());
                }
            }
            Ok(())
        }
    }

    fn permissions_required() -> &'static [Permissions];
}
impl PermissionCheck for () {
    fn permissions_required() -> &'static [Permissions] {
        &[]
    }
}
#[derive(Debug, Error)]
pub enum PermissionCheckError {
    #[error(transparent)]
    DatabaseError(#[from] DBError),
    #[error(transparent)]
    MissingPermission(#[from] MissingPermission),
}
impl From<Permissions> for PermissionCheckError {
    fn from(perm: Permissions) -> Self {
        Self::MissingPermission(MissingPermission::from(perm))
    }
}
