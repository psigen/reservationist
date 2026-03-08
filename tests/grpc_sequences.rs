mod common;

use common::scenarios::{acquire_for, happy_path_reserve, overlap_pair, release_for};
use reservationist::pb::reservationist::v1::reservation_service_client::ReservationServiceClient;
use reservationist::pb::reservationist::v1::reservation_service_server::ReservationServiceServer;
use reservationist::pb::reservationist::v1::{AcquireRequest, ReleaseRequest};
use reservationist::server::ReservationServiceImpl;
use tokio::sync::oneshot;
use tokio_stream::wrappers::TcpListenerStream;
use tonic::Code;
use tonic::transport::{Channel, Server};

async fn start_test_server() -> (
    ReservationServiceClient<Channel>,
    oneshot::Sender<()>,
    tokio::task::JoinHandle<()>,
) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind test listener");
    let addr = listener.local_addr().expect("read local address");
    let incoming = TcpListenerStream::new(listener);

    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let handle = tokio::spawn(async move {
        let service = ReservationServiceImpl::new();
        Server::builder()
            .add_service(ReservationServiceServer::new(service))
            .serve_with_incoming_shutdown(incoming, async {
                let _ = shutdown_rx.await;
            })
            .await
            .expect("test server should run");
    });

    let endpoint = format!("http://{addr}");
    let client = ReservationServiceClient::connect(endpoint)
        .await
        .expect("connect test grpc client");

    (client, shutdown_tx, handle)
}

async fn shutdown_server(shutdown_tx: oneshot::Sender<()>, handle: tokio::task::JoinHandle<()>) {
    let _ = shutdown_tx.send(());
    let _ = handle.await;
}

#[tokio::test]
async fn grpc_reserve_acquire_release_happy_path_succeeds() {
    let (mut client, shutdown_tx, handle) = start_test_server().await;

    let reserve = client
        .reserve(happy_path_reserve().to_request())
        .await
        .expect("reserve should succeed")
        .into_inner();
    assert_eq!(reserve.status, "RESERVED");

    let acquire = client
        .acquire(acquire_for(&reserve.reservation_id))
        .await
        .expect("acquire should succeed")
        .into_inner();
    assert_eq!(acquire.status, "ACQUIRED");

    let release = client
        .release(release_for(&reserve.reservation_id, &acquire.lock_token))
        .await
        .expect("release should succeed")
        .into_inner();
    assert_eq!(release.status, "RELEASED");

    shutdown_server(shutdown_tx, handle).await;
}

#[tokio::test]
async fn grpc_invalid_order_sequences_fail_with_expected_codes() {
    let (mut client, shutdown_tx, handle) = start_test_server().await;

    let acquire_err = client
        .acquire(AcquireRequest {
            reservation_id: "missing".to_string(),
        })
        .await
        .expect_err("acquire without reserve should fail");
    assert_eq!(acquire_err.code(), Code::NotFound);

    let reserve = client
        .reserve(happy_path_reserve().to_request())
        .await
        .expect("reserve should succeed")
        .into_inner();

    let release_err = client
        .release(ReleaseRequest {
            reservation_id: reserve.reservation_id.clone(),
            lock_token: "unused".to_string(),
        })
        .await
        .expect_err("release before acquire should fail");
    assert_eq!(release_err.code(), Code::FailedPrecondition);

    let acquire = client
        .acquire(acquire_for(&reserve.reservation_id))
        .await
        .expect("first acquire should succeed")
        .into_inner();

    let second_acquire_err = client
        .acquire(acquire_for(&reserve.reservation_id))
        .await
        .expect_err("second acquire should fail");
    assert_eq!(second_acquire_err.code(), Code::FailedPrecondition);

    client
        .release(release_for(&reserve.reservation_id, &acquire.lock_token))
        .await
        .expect("first release should succeed");

    let second_release_err = client
        .release(release_for(&reserve.reservation_id, &acquire.lock_token))
        .await
        .expect_err("second release should fail");
    assert_eq!(second_release_err.code(), Code::FailedPrecondition);

    shutdown_server(shutdown_tx, handle).await;
}

#[tokio::test]
async fn grpc_overlapping_reservations_fail_with_already_exists() {
    let (mut client, shutdown_tx, handle) = start_test_server().await;
    let (first, second) = overlap_pair();

    client
        .reserve(first.to_request())
        .await
        .expect("first reserve should succeed");

    let overlap_err = client
        .reserve(second.to_request())
        .await
        .expect_err("overlapping reserve should fail");
    assert_eq!(overlap_err.code(), Code::AlreadyExists);

    shutdown_server(shutdown_tx, handle).await;
}
