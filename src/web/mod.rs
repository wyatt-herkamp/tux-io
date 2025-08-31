use anyhow::Context;
use tux_io_lib::database::{MIGRATOR, prelude::PgPool};

use crate::{config::Config, logging, state::TuxIoState};

pub mod authorization;
pub mod console;
pub mod middleware;
pub mod s3;
pub fn start(config: Config) -> anyhow::Result<()> {
    let mut runtime = tokio::runtime::Builder::new_multi_thread();
    runtime.enable_all();
    if let Some(thread_count) = config.runtime.thread_count {
        runtime.worker_threads(thread_count);
    }
    let runtime = runtime.build().context("Failed to create Tokio runtime")?;

    runtime.block_on(start_inner(config))?;
    Ok(())
}

async fn start_inner(config: Config) -> anyhow::Result<()> {
    let Config {
        mode,
        console,
        service,
        log,
        runtime,
        database,
    } = config;
    logging::init(log)?;

    let database_config = database.try_into()?;
    let database = PgPool::connect_with(database_config)
        .await
        .context("Could not connect to database")?;

    MIGRATOR.run(&database).await?;
    let state = TuxIoState::new(database);

    let console = if let Some(console) = console {
        let state = state.clone();

        let task = tokio::spawn(async move { console::start_console(console, state).await });
        Some(task)
    } else {
        None
    };

    let s3 = {
        let state = state.clone();
        tokio::spawn(async move { s3::start_s3_service(service, state).await })
    };
    s3.await??;
    Ok(())
}
