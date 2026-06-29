mod adapters;
mod domain;
mod ports;

use adapters::{S3StorageAdapter, create_router};
use common_cloud::{AwsClient, config::load_cloud_config};
use domain::StorageService;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    println!("🚀 Starting API Service with Hexagonal Architecture...");

    // 1. โหลด AWS Config กลาง (ระบุ Region ap-southeast-2 ตามตำแหน่งที่ตั้งของ Bucket)
    let aws_config = load_cloud_config(Some("ap-southeast-2")).await;

    // 2. สร้าง AwsClient
    let aws_client = AwsClient::new(&aws_config);

    // 3. Dependency Injection: ขับเคลื่อนด้วย Hexagonal Architecture
    // Outbound Adapter -> ห่อหุ้ม AwsClient ให้เป็นไปตาม Driven Port (StoragePort)
    let storage_adapter = Arc::new(S3StorageAdapter::new(aws_client));

    // Domain Service -> รับ Outbound Port เข้ามาทำงาน Business Logic และตอบสนองในฐานะ Driving Port
    let storage_service = Arc::new(StorageService::new(storage_adapter));

    // 4. Inbound Adapter -> สร้าง HTTP Router โดยแนบ Driving Port (StorageServicePort)
    let app = create_router(storage_service);

    // 5. เริ่มรันเซิร์ฟเวอร์ที่ Port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("📡 Server listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
