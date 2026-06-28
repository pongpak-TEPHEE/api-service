use tower_http::cors::CorsLayer;

/// สร้าง CorsLayer สำหรับอนุญาตให้ Frontend (React) เชื่อมต่อ API ได้
pub fn create_cors_layer() -> CorsLayer {
    // ในโหมด Local Development อนุญาตทุก Origin, Methods, และ Headers
    CorsLayer::very_permissive()
}
