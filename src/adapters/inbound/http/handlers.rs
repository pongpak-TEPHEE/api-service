use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use std::sync::Arc;
use crate::ports::StorageServicePort;

/// GET /api/state/:bucket -> ดึงข้อมูลโครงสร้างโฟลเดอร์และเมตาดาต้า (State) จาก S3
pub async fn get_state_handler(
    State(service): State<Arc<dyn StorageServicePort>>,
    Path(bucket): Path<String>,
) -> impl IntoResponse {
    println!("📥 [GET] /api/state/{} - Processing request...", bucket);
    match service.get_state(&bucket).await {
        Ok(json_val) => {
            Json(serde_json::json!({ "status": "success", "data": json_val })).into_response()
        }
        Err(e) => {
            println!("❌ [GET] /api/state/{} - Failed: {}", bucket, e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "status": "error", "message": e }))).into_response()
        }
    }
}

/// POST /api/state/:bucket -> บันทึกโครงสร้างโฟลเดอร์และเมตาดาต้าลง S3
pub async fn save_state_handler(
    State(service): State<Arc<dyn StorageServicePort>>,
    Path(bucket): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    match service.save_state(&bucket, payload).await {
        Ok(code) => {
            println!("✅ [POST] /api/state/{} - Successfully saved state (status: {})", bucket, code);
            Json(serde_json::json!({ "status": "success", "aws_status": code })).into_response()
        }
        Err(e) => {
            println!("❌ [POST] /api/state/{} - Failed to save state: {}", bucket, e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "status": "error", "message": e }))).into_response()
        }
    }
}

/// GET /api/files/:bucket -> ดึงรายชื่อไฟล์ทั้งหมดใน Bucket
pub async fn list_files_handler(
    State(service): State<Arc<dyn StorageServicePort>>,
    Path(bucket): Path<String>,
) -> impl IntoResponse {
    println!("📂 [GET] /api/files/{} - Listing all files...", bucket);
    match service.list_files(&bucket).await {
        Ok(files) => {
            println!("✅ [GET] /api/files/{} - Found {} files", bucket, files.len());
            Json(serde_json::json!({ "status": "success", "files": files })).into_response()
        }
        Err(e) => {
            println!("❌ [GET] /api/files/{} - Failed to list files: {}", bucket, e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "status": "error", "message": e }))).into_response()
        }
    }
}

/// GET /api/files/:bucket/:key -> ดาวน์โหลดไฟล์
pub async fn download_file_handler(
    State(service): State<Arc<dyn StorageServicePort>>,
    Path((bucket, key)): Path<(String, String)>,
) -> impl IntoResponse {
    println!("⬇️ [GET] /api/files/{}/{} - Downloading file...", bucket, key);
    match service.download_file(&bucket, &key).await {
        Ok(data) => {
            println!("✅ [GET] /api/files/{}/{} - Downloaded successfully ({} bytes)", bucket, key, data.len());
            data.into_response()
        }
        Err(e) => {
            println!("❌ [GET] /api/files/{}/{} - Download failed: {}", bucket, key, e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "status": "error", "message": e }))).into_response()
        }
    }
}

/// POST /api/files/:bucket/:key -> อัปโหลดไฟล์
pub async fn upload_file_handler(
    State(service): State<Arc<dyn StorageServicePort>>,
    Path((bucket, key)): Path<(String, String)>,
    body: axum::body::Bytes,
) -> impl IntoResponse {
    let data = body.to_vec();
    println!("⬆️ [POST] /api/files/{}/{} - Uploading file ({} bytes)...", bucket, key, data.len());
    match service.upload_file(&bucket, &key, data).await {
        Ok(code) => {
            println!("✅ [POST] /api/files/{}/{} - Uploaded successfully (status: {})", bucket, key, code);
            Json(serde_json::json!({ "status": "success", "aws_status": code })).into_response()
        }
        Err(e) => {
            println!("❌ [POST] /api/files/{}/{} - Upload failed: {}", bucket, key, e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "status": "error", "message": e }))).into_response()
        }
    }
}

/// DELETE /api/files/:bucket/:key -> ลบไฟล์
pub async fn delete_file_handler(
    State(service): State<Arc<dyn StorageServicePort>>,
    Path((bucket, key)): Path<(String, String)>,
) -> impl IntoResponse {
    println!("🗑️ [DELETE] /api/files/{}/{} - Deleting file...", bucket, key);
    match service.delete_file(&bucket, &key).await {
        Ok(code) => {
            println!("✅ [DELETE] /api/files/{}/{} - Deleted successfully (status: {})", bucket, key, code);
            Json(serde_json::json!({ "status": "success", "aws_status": code })).into_response()
        }
        Err(e) => {
            println!("❌ [DELETE] /api/files/{}/{} - Delete failed: {}", bucket, key, e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "status": "error", "message": e }))).into_response()
        }
    }
}
