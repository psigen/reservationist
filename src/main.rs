use std::net::SocketAddr;

use reservationist::clock_server::ClockServiceImpl;
use reservationist::config::AppConfig;
use reservationist::pb::reservationist::v1::clock_service_server::ClockServiceServer;
use reservationist::pb::reservationist::v1::reservation_service_server::ReservationServiceServer;
use reservationist::server::ReservationServiceImpl;
use tonic::transport::Server;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cfg = AppConfig::load()?;
    let addr: SocketAddr = format!("{}:{}", cfg.grpc_bind_host, cfg.grpc_bind_port).parse()?;

    info!(%addr, "starting reservationist gRPC server");

    Server::builder()
        .add_service(ReservationServiceServer::new(ReservationServiceImpl::new()))
        .add_service(ClockServiceServer::new(ClockServiceImpl::new()))
        .serve(addr)
        .await?;

    Ok(())
}
