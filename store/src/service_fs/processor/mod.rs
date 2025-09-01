use std::{path::PathBuf, sync::Arc};

use flume::Receiver;
use tokio::sync::Notify;
use tracing::{error, info_span};

use crate::service_fs::path::ObjectPath;
#[derive(Debug, Clone)]
pub enum FsEvent {
    NewFile {
        path: ObjectPath,
        directory_path: PathBuf,
    },
    DeleteFile {
        path: ObjectPath,
    },
}
#[derive(Debug, Clone)]
pub struct FSObjectProcessor {
    pub events: Receiver<FsEvent>,
    pub base_path: PathBuf,
    pub notify: Arc<Notify>,
}
impl FSObjectProcessor {
    fn new_file(
        path: ObjectPath,
        directory: PathBuf,
        base_path: PathBuf,
    ) -> Result<(), anyhow::Error> {
        let span = info_span!("New File", path = %path, directory = %directory.display());
        let _enter = span.enter();
        // We are going to loop backwards on directory path until we hit base_path
        let mut current_path = directory.parent().unwrap().to_path_buf();
        loop {
            crate::service_fs::files::directory::add_object(path.clone(), &current_path)?;

            if current_path == base_path {
                break;
            }
            let Some(parent) = current_path.parent() else {
                error!("Reached root directory without finding base path");
                break;
            };
            current_path = parent.to_path_buf();
        }
        Ok(())
    }
    pub async fn handle_event(&self, event: FsEvent) -> Result<(), anyhow::Error> {
        match event {
            FsEvent::NewFile {
                path,
                directory_path,
            } => {
                let base_dir = self.base_path.clone();
                tokio::task::spawn_blocking(move || Self::new_file(path, directory_path, base_dir))
                    .await??;
            }
            FsEvent::DeleteFile { path } => {
                tracing::info!("File deleted: {}", path);
            }
        }
        Ok(())
    }
    pub async fn run(self) {
        loop {
            tokio::select! {
                _ = self.notify.notified() => {
                    break;
                }
                event = self.events.recv_async() => {
                    let Ok(event) = event else {
                        break;
                    };
                    tracing::info!("File system event: {:?}", event);
                    if let Err(err) = self.handle_event(event).await {
                        tracing::error!("Error handling file system event: {}", err);
                    }
                }
            }
        }
    }
}
