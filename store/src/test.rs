use std::path::PathBuf;

const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");
pub fn get_test_fs_object_store_path() -> PathBuf {
    let result = PathBuf::from(MANIFEST_DIR).join("test_data/fs_object_store");
    if !result.exists() {
        std::fs::create_dir_all(&result).unwrap();
    }

    result
}
pub fn init_logger() {
    use tracing::{error, info, level_filters::LevelFilter};
    use tracing_subscriber::{Layer, filter, layer::SubscriberExt, util::SubscriberInitExt};
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let stdout_log = tracing_subscriber::fmt::layer().pretty().without_time();
        tracing_subscriber::registry()
            .with(
                stdout_log.with_filter(
                    filter::Targets::new()
                        .with_target("tux_io_store", LevelFilter::TRACE)
                        .with_target("tux_io_encoding", LevelFilter::DEBUG),
                ),
            )
            .init();
    });
    info!("Logger initialized");
    error!("This is an error message");
}
