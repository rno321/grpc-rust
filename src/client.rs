use auth_service::auth_service_client::AuthServiceClient;
use auth_service::{SignInReq, SignInResp, SignOutReq, SignOutResp, User};
use tonic::{Request, Response, Status};

pub mod auth_service {
    tonic::include_proto!("auth");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client=AuthServiceClient::connect("http://[::1]:50051").await?;
    let request = Request::new(SignInReq {
        username: "test".to_string(),
        password: "test".to_string(),
    });
    let response = client.sign_in(request).await?;
    println!("Response: {:?}", response);
    Ok(())
}
