use service::auth::authentication_service;
use tonic::transport::Server;
mod service;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing subscriber for logging
    tracing_subscriber::fmt::init();
    
    let addr = "[::1]:50051".parse()?;
    let auth_service = authentication_service();
    println!("Server is running on {}", addr);
    Server::builder()
        .add_service(auth_service)
        .serve(addr)
        .await?;
    
    Ok(())
}
