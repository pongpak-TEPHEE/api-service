use async_trait::async_trait;
use common_cloud::{AwsClient, CloudStorage};
use crate::ports::StoragePort;

/// Outbound Adapter: เชื่อมต่อระหว่าง Driven Port (StoragePort) กับ AWS S3 (ผ่าน common_cloud::AwsClient)
pub struct S3StorageAdapter {
    client: AwsClient,
}

impl S3StorageAdapter {
    pub fn new(client: AwsClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl StoragePort for S3StorageAdapter {
    async fn upload(&self, bucket: &str, key: &str, data: Vec<u8>) -> Result<u16, String> {
        self.client.upload(bucket, key, data).await
    }

    async fn download(&self, bucket: &str, key: &str) -> Result<Vec<u8>, String> {
        self.client.download_file(bucket, key).await
    }

    async fn list_files(&self, bucket: &str) -> Result<Vec<String>, String> {
        self.client.list_files(bucket).await
    }

    async fn delete(&self, bucket: &str, key: &str) -> Result<u16, String> {
        self.client.delete_file(bucket, key).await
    }
}
