use auth_service::auth_service_server::{AuthService, AuthServiceServer};
use auth_service::{SignInReq, SignInResp, SignOutReq, SignOutResp, User};
use tonic::{Request, Response, Status};

pub mod auth_service {

    tonic::include_proto!("auth");
}

#[derive(Debug, Default)]
pub struct AuthenticationService {}

#[tonic::async_trait]
impl AuthService for AuthenticationService {
    async fn sign_in(
        &self,
        request: Request<SignInReq>
    ) -> Result<Response<SignInResp>, Status> {
        tracing::info!("sign_in called from {:?}", request.remote_addr());
        let user: SignInReq = request.into_inner();
        let reply: SignInResp = SignInResp {
            user: Some(auth_service::User {
                first_name: user.username,
                last_name: user.password,
            }),
            token: "".to_string(),
            refresh_token: "".to_string(),
        };
        Ok(Response::new(reply))
    }
    async fn sign_out(
        &self,
        request: Request<SignOutReq>
    ) -> Result<Response<SignOutResp>, Status> {
        tracing::info!("sign_out called from {:?}", request.remote_addr());
        let user: SignOutReq = request.into_inner();
        let reply: SignOutResp = SignOutResp {};
        Ok(Response::new(reply))
    }
    async fn sign_up(
        &self,
        request: Request<User>
    ) -> Result<Response<User>, Status> {
        tracing::info!("sign_up called from {:?}", request.remote_addr());
        let user: User = request.into_inner();
        let reply: User = User {
            first_name: user.first_name,
            last_name: user.last_name,
        };
        Ok(Response::new(reply))
    }
    async fn update(
        &self,
        request: Request<User>
    ) -> Result<Response<User>, Status> {
        tracing::info!("update called from {:?}", request.remote_addr());
        let user: User = request.into_inner();
        let reply: User = User {
            first_name: user.first_name,
            last_name: user.last_name,
        };
        Ok(Response::new(reply))
    }
}

pub fn authentication_service() -> AuthServiceServer<AuthenticationService> {
    AuthServiceServer::new(AuthenticationService::default())
}