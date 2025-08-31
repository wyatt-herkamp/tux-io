use sqlx::PgPool;

use crate::{auth::permissions::Permissions, database::DBError};

pub mod permissions;
pub mod user;
pub trait HasPermissions {
    fn has_permission(
        &self,
        permission: Permissions,
        db: &PgPool,
    ) -> impl Future<Output = Result<bool, DBError>> + Send;
}
