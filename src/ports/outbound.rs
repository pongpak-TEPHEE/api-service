use async_trait::async_trait;

/// Driven Port: Interface สำหรับการโต้ตอบกับระบบจัดเก็บไฟล์ภายนอก (Cloud Storage / S3)
#[async_trait]
pub trait StoragePort: Send + Sync {
    /// อัปโหลดข้อมูลไฟล์ขึ้น Storage
    async fn upload(&self, bucket: &str, key: &str, data: Vec<u8>) -> Result<u16, String>;
    
    /// ดาวน์โหลดข้อมูลไฟล์จาก Storage
    async fn download(&self, bucket: &str, key: &str) -> Result<Vec<u8>, String>;
    
    /// ดึงรายชื่อไฟล์ทั้งหมดใน Bucket
    async fn list_files(&self, bucket: &str) -> Result<Vec<String>, String>;
    
    /// ลบไฟล์ออกจาก Storage
    async fn delete(&self, bucket: &str, key: &str) -> Result<u16, String>;
}
