pub mod config;

use sqlx::{PgPool, migrate::Migrator, postgres::PgConnectOptions};
use tracing::info;
pub static MIGRATOR: Migrator = sqlx::migrate!();
#[derive(thiserror::Error, Debug)]
pub enum DBError {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error(transparent)]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("{0}")]
    Other(&'static str),
    #[error("Invalid host must be in the format host:port got `{0}`")]
    InvalidHost(String),
    #[error("Update Did Not Affect Any Rows")]
    NoRowsAffected,
    #[error("Dependent Type Not Found: {0}")]
    DependentTypeNotFound(Box<dyn std::error::Error + Send + Sync + 'static>),
}
impl DBError {
    pub fn dependent_type_not_found<E: std::error::Error + Send + Sync + 'static>(err: E) -> Self {
        DBError::DependentTypeNotFound(Box::new(err))
    }
}

pub type DBResult<T> = Result<T, DBError>;
/// Database Related Prelude
pub mod prelude {
    pub use chrono::{DateTime, FixedOffset, Local, NaiveDate};
    pub use pg_extended_sqlx_queries::prelude::*;
    pub use sqlx::{FromRow, PgPool, Postgres, QueryBuilder, postgres::PgRow, prelude::*};
    pub use tracing::{debug, error, info, instrument, trace, warn};

    pub use super::{DBError, DBResult};
}
pub async fn connect(config: PgConnectOptions, run_migrations: bool) -> Result<PgPool, DBError> {
    let database = PgPool::connect_with(config).await?;
    if run_migrations {
        info!("Running migrations");
        MIGRATOR.run(&database).await?;
    }
    Ok(database)
}
