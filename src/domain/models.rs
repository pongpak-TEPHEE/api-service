use serde_json::Value;

/// คืนค่าโครงสร้างเริ่มต้น (Default State) ของ Mini Drive ในกรณีที่ยังไม่มีไฟล์ State หรือไฟล์เดิมเสียหาย
pub fn default_clean_state() -> Value {
    serde_json::json!({
        "items": [],
        "buckets": [
            { "id": "bucket-work", "name": "Work Projects", "color": "indigo" },
            { "id": "bucket-finance", "name": "Financial Records", "color": "emerald" },
            { "id": "bucket-creative", "name": "Creative Ideas", "color": "purple" },
            { "id": "bucket-urgent", "name": "Urgent Tasks", "color": "rose" },
            { "id": "bucket-personal", "name": "Personal Vault", "color": "cyan" }
        ]
    })
}
