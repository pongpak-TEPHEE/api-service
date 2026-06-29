use async_trait::async_trait;

/// Driving Port: Interface สำหรับให้ Inbound Adapters (เช่น HTTP Handlers) เรียกใช้งาน Business Logic
#[async_trait]
pub trait StorageServicePort: Send + Sync {
    /// ดึงข้อมูล State ของ Mini Drive (หากไม่พบหรือเสียให้คืนค่า Default State)
    async fn get_state(&self, bucket: &str) -> Result<serde_json::Value, String>;
    
    /// บันทึกข้อมูล State ของ Mini Drive ลง Storage
    async fn save_state(&self, bucket: &str, payload: serde_json::Value) -> Result<u16, String>;
    
    /// ดึงรายชื่อไฟล์ทั้งหมดใน Bucket
    async fn list_files(&self, bucket: &str) -> Result<Vec<String>, String>;
    
    /// ดาวน์โหลดเนื้อหาไฟล์
    async fn download_file(&self, bucket: &str, key: &str) -> Result<Vec<u8>, String>;
    
    /// อัปโหลดไฟล์ใหม่
    async fn upload_file(&self, bucket: &str, key: &str, data: Vec<u8>) -> Result<u16, String>;
    
    /// ลบไฟล์ออกจากระบบ
    async fn delete_file(&self, bucket: &str, key: &str) -> Result<u16, String>;
}
