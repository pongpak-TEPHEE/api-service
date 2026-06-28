mod cors;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use common_cloud::{config::load_cloud_config, AwsClient, CloudStorage};
use std::sync::Arc;

struct AppState {
    client: AwsClient,
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    println!("🚀 Starting API Service...");

    // 1. โหลด AWS Config กลาง (ระบุ Region ap-southeast-2 ตามตำแหน่งที่ตั้งของ Bucket)
    let aws_config = load_cloud_config(Some("ap-southeast-2")).await;

    // 2. สร้าง AwsClient และใส่ Arc เพื่อแชร์ State ใน Axum
    let client = AwsClient::new(&aws_config);
    let shared_state = Arc::new(AppState { client });

    // 3. กำหนดเส้นทาง API (API Routes) เชื่อมต่อกับ common-cloud และแนบ CORS Middleware
    let app = Router::new()
        .route("/api/state/:bucket", get(get_state_handler))
        .route("/api/state/:bucket", post(save_state_handler))
        .route("/api/files/:bucket", get(list_files_handler))
        .route("/api/files/:bucket/:key", get(download_file_handler))
        .route("/api/files/:bucket/:key", post(upload_file_handler))
        .route("/api/files/:bucket/:key", delete(delete_file_handler))
        .layer(cors::create_cors_layer())
        .with_state(shared_state);

    // 4. เริ่มรันเซิร์ฟเวอร์ที่ Port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("📡 Server listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}

// === API Handlers ===

/// GET /api/state/:bucket -> ดึงข้อมูลโครงสร้างโฟลเดอร์และเมตาดาต้า (State) จาก S3
async fn get_state_handler(
    State(state): State<Arc<AppState>>,
    Path(bucket): Path<String>,
) -> impl IntoResponse {
    println!("📥 [GET] /api/state/{} - Fetching state...", bucket);
    match state.client.download_file(&bucket, "_mini_drive_state.json").await {
        Ok(data) => {
            if let Ok(json_val) = serde_json::from_slice::<serde_json::Value>(&data) {
                println!("✅ [GET] /api/state/{} - Successfully fetched state ({} bytes)", bucket, data.len());
                Json(serde_json::json!({ "status": "success", "data": json_val })).into_response()
            } else {
                println!("⚠️ [GET] /api/state/{} - Corrupted state file found", bucket);
                Json(serde_json::json!({ "status": "error", "message": "Corrupted state file" })).into_response()
            }
        }
        Err(_) => {
            println!("ℹ️ [GET] /api/state/{} - State file not found, returning default clean state", bucket);
            let default_state = serde_json::json!({
                "items": [],
                "buckets": [
                    { "id": "bucket-work", "name": "Work Projects", "color": "indigo" },
                    { "id": "bucket-finance", "name": "Financial Records", "color": "emerald" },
                    { "id": "bucket-creative", "name": "Creative Ideas", "color": "purple" },
                    { "id": "bucket-urgent", "name": "Urgent Tasks", "color": "rose" },
                    { "id": "bucket-personal", "name": "Personal Vault", "color": "cyan" }
                ]
            });
            Json(serde_json::json!({ "status": "success", "data": default_state })).into_response()
        }
    }
}

/// POST /api/state/:bucket -> บันทึกโครงสร้างโฟลเดอร์และเมตาดาต้าลง S3
async fn save_state_handler(
    State(state): State<Arc<AppState>>,
    Path(bucket): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    match serde_json::to_vec(&payload) {
        Ok(bytes) => {
            println!("💾 [POST] /api/state/{} - Saving state ({} bytes)...", bucket, bytes.len());
            match state.client.upload(&bucket, "_mini_drive_state.json", bytes).await {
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
        Err(e) => {
            println!("❌ [POST] /api/state/{} - Payload serialization failed: {}", bucket, e);
            (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "status": "error", "message": e.to_string() }))).into_response()
        }
    }
}

/// GET /api/files/:bucket -> ดึงรายชื่อไฟล์ทั้งหมดใน Bucket
async fn list_files_handler(
    State(state): State<Arc<AppState>>,
    Path(bucket): Path<String>,
) -> impl IntoResponse {
    println!("📂 [GET] /api/files/{} - Listing all files...", bucket);
    match state.client.list_files(&bucket).await {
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
async fn download_file_handler(
    State(state): State<Arc<AppState>>,
    Path((bucket, key)): Path<(String, String)>,
) -> impl IntoResponse {
    println!("⬇️ [GET] /api/files/{}/{} - Downloading file...", bucket, key);
    match state.client.download_file(&bucket, &key).await {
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
async fn upload_file_handler(
    State(state): State<Arc<AppState>>,
    Path((bucket, key)): Path<(String, String)>,
    body: axum::body::Bytes,
) -> impl IntoResponse {
    let data = body.to_vec();
    println!("⬆️ [POST] /api/files/{}/{} - Uploading file ({} bytes)...", bucket, key, data.len());
    match state.client.upload(&bucket, &key, data).await {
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
async fn delete_file_handler(
    State(state): State<Arc<AppState>>,
    Path((bucket, key)): Path<(String, String)>,
) -> impl IntoResponse {
    println!("🗑️ [DELETE] /api/files/{}/{} - Deleting file...", bucket, key);
    match state.client.delete_file(&bucket, &key).await {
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