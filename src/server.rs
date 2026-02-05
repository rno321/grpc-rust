use service::auth::authentication_service;
use tonic::{transport::Server};
use tower::ServiceBuilder;
mod service;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let auth_service = authentication_service();
    println!("Server is running on {}", addr);
    Server::builder()
        .layer(ServiceBuilder::new().layer(tower_http::trace::TraceLayer::new_for_grpc()))
        .add_service(auth_service)
        .serve(addr)
        .await?;
    // Log each incoming connection/request
    // Note: Tonic allows logging middleware at the tower layer, but for a basic illustration,
    // we'll log just before Server::builder is awaited.

    println!("Waiting for incoming gRPC requests...");
    Ok(())
}
