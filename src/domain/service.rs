use std::sync::Arc;
use async_trait::async_trait;
use crate::ports::{StoragePort, StorageServicePort}; // StoragePort is outbound port, StorageServicePort is inbound port
use crate::domain::models::default_clean_state;

/// Domain Service: ศูนย์รวม Business Logic ที่เชื่อมต่อกับ Outbound Port (StoragePort) และให้บริการแก่ Inbound Port
pub struct StorageService {
    storage_port: Arc<dyn StoragePort>,
}

impl StorageService {
    pub fn new(storage_port: Arc<dyn StoragePort>) -> Self {
        Self { storage_port }
    }
}

#[async_trait]
impl StorageServicePort for StorageService { // inplement with inbound port
    async fn get_state(&self, bucket: &str) -> Result<serde_json::Value, String> {
        println!("📥 [Domain Service] Fetching state for bucket: {}", bucket);
        match self.storage_port.download(bucket, "_mini_drive_state.json").await {
            Ok(data) => {
                if let Ok(json_val) = serde_json::from_slice::<serde_json::Value>(&data) {
                    println!("✅ [Domain Service] Successfully parsed state ({} bytes)", data.len());
                    Ok(json_val)
                } else {
                    println!("⚠️ [Domain Service] Corrupted state file found, returning default clean state");
                    Ok(default_clean_state())
                }
            }
            Err(_) => {
                println!("ℹ️ [Domain Service] State file not found, returning default clean state");
                Ok(default_clean_state())
            }
        }
    }

    async fn save_state(&self, bucket: &str, payload: serde_json::Value) -> Result<u16, String> {
        match serde_json::to_vec(&payload) {
            Ok(bytes) => {
                println!("💾 [Domain Service] Saving state ({} bytes) to bucket: {}...", bytes.len(), bucket);
                self.storage_port.upload(bucket, "_mini_drive_state.json", bytes).await
            }
            Err(e) => Err(format!("Payload serialization failed: {}", e)),
        }
    }

    async fn list_files(&self, bucket: &str) -> Result<Vec<String>, String> {
        println!("📂 [Domain Service] Listing files in bucket: {}", bucket);
        self.storage_port.list_files(bucket).await
    }

    async fn download_file(&self, bucket: &str, key: &str) -> Result<Vec<u8>, String> {
        println!("⬇️ [Domain Service] Downloading file: {}/{}", bucket, key);
        self.storage_port.download(bucket, key).await
    }

    async fn upload_file(&self, bucket: &str, key: &str, data: Vec<u8>) -> Result<u16, String> {
        println!("⬆️ [Domain Service] Uploading file: {}/{} ({} bytes)...", bucket, key, data.len());
        self.storage_port.upload(bucket, key, data).await
    }

    async fn delete_file(&self, bucket: &str, key: &str) -> Result<u16, String> {
        println!("🗑️ [Domain Service] Deleting file: {}/{}", bucket, key);
        self.storage_port.delete(bucket, key).await
    }
}
