use axum::{
    routing::{delete, get, post},
    Router,
};
use std::sync::Arc;
use crate::ports::StorageServicePort;
use super::handlers::*;
use super::cors::create_cors_layer;

/// สร้าง Axum Router สำหรับรับ HTTP Request และเชื่อมโยงเข้ากับ Driving Port (StorageServicePort)
pub fn create_router(service: Arc<dyn StorageServicePort>) -> Router {
    Router::new()
        .route("/api/state/:bucket", get(get_state_handler))
        .route("/api/state/:bucket", post(save_state_handler))
        .route("/api/files/:bucket", get(list_files_handler))
        .route("/api/files/:bucket/:key", get(download_file_handler))
        .route("/api/files/:bucket/:key", post(upload_file_handler))
        .route("/api/files/:bucket/:key", delete(delete_file_handler))
        .layer(create_cors_layer())
        .with_state(service)
}
