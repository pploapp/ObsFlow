use async_trait::async_trait;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::sync::Mutex;

use anyhow::{Context, Result};

use crate::event::Event;
use crate::outputs::Output;

const ROTATION_SIZE_BYTES: u64 = 10 * 1024 * 1024; // 10MB

pub struct FileOutput {
    pub path: PathBuf,
    writer: Arc<Mutex<BufWriter<File>>>,
    current_size: Arc<Mutex<u64>>,
}

impl FileOutput {
    pub async fn new(path: PathBuf) -> Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .await
            .with_context(|| format!("Failed to open file for writing: {}", path.display()))?;

        let metadata = file
            .metadata()
            .await
            .with_context(|| format!("Failed to get file metadata: {}", path.display()))?;
        let current_size = metadata.len();

        Ok(Self {
            path,
            writer: Arc::new(Mutex::new(BufWriter::new(file))),
            current_size: Arc::new(Mutex::new(current_size)),
        })
    }

    async fn rotate_if_needed(&self) -> Result<()> {
        let size = *self.current_size.lock().await;
        if size >= ROTATION_SIZE_BYTES {
            let mut writer = self.writer.lock().await;
            writer.flush().await.context("Failed to flush file before rotation")?;

            let rotated_path = Self::rotated_path(&self.path);
            tokio::fs::rename(&self.path, &rotated_path)
                .await
                .with_context(|| {
                    format!(
                        "Failed to rotate file from {} to {}",
                        self.path.display(),
                        rotated_path.display()
                    )
                })?;

            let new_file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
                .await
                .with_context(|| format!("Failed to open new file after rotation: {}", self.path.display()))?;

            *writer = BufWriter::new(new_file);
            *self.current_size.lock().await = 0;
            tracing::info!("Rotated output file to {}", rotated_path.display());
        }
        Ok(())
    }

    fn rotated_path(path: &PathBuf) -> PathBuf {
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        if let Some(stem) = path.file_stem() {
            let mut new_name = stem.to_os_string();
            new_name.push(format!(".{}", timestamp));
            if let Some(ext) = path.extension() {
                new_name.push(".");
                new_name.push(ext);
            }
            path.with_file_name(new_name)
        } else {
            path.with_file_name(format!(".{}", timestamp))
        }
    }
}

#[async_trait]
impl Output for FileOutput {
    async fn write(&self, event: Event) -> Result<()> {
        self.rotate_if_needed().await?;

        let json = serde_json::to_string(&event)
            .context("Failed to serialize event to JSON")?;
        let line = format!("{}\n", json);
        let bytes = line.as_bytes();

        let mut writer = self.writer.lock().await;
        writer
            .write_all(bytes)
            .await
            .with_context(|| format!("Failed to write to file: {}", self.path.display()))?;

        drop(writer);
        *self.current_size.lock().await += bytes.len() as u64;

        Ok(())
    }
}
