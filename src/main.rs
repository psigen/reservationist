use std::net::SocketAddr;

use reservationist::pb::reservationist::v1::reservation_service_server::ReservationServiceServer;
use reservationist::server::ReservationServiceImpl;
use tonic::transport::Server;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let addr: SocketAddr = std::env::var("RESERVATIONIST_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:50051".to_string())
        .parse()?;

    info!(%addr, "starting reservationist gRPC server");

    Server::builder()
        .add_service(ReservationServiceServer::new(ReservationServiceImpl::new()))
        .serve(addr)
        .await?;

    Ok(())
}
