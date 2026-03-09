mod common;

use common::scenarios::{
    acquire_for, cancel_placeholder_request, delete_placeholder_request,
    exchange_placeholder_request, get_placeholder_request, happy_path_reserve,
    list_placeholder_request, overlap_pair, release_for, watch_placeholder_request,
};
use reservationist::clock_server::ClockServiceImpl;
use reservationist::pb::reservationist::v1::clock_service_client::ClockServiceClient;
use reservationist::pb::reservationist::v1::clock_service_server::ClockServiceServer;
use reservationist::pb::reservationist::v1::reservation_service_client::ReservationServiceClient;
use reservationist::pb::reservationist::v1::reservation_service_server::ReservationServiceServer;
use reservationist::pb::reservationist::v1::{AcquireRequest, ClockGetRequest, ClockSetRequest, ReleaseRequest};
use reservationist::server::ReservationServiceImpl;
use tokio::sync::oneshot;
use tokio_stream::wrappers::TcpListenerStream;
use tonic::Code;
use tonic::transport::{Channel, Server};

async fn start_test_server() -> (
    ReservationServiceClient<Channel>,
    ClockServiceClient<Channel>,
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
        let clock_service = ClockServiceImpl::new();
        Server::builder()
            .add_service(ReservationServiceServer::new(service))
            .add_service(ClockServiceServer::new(clock_service))
            .serve_with_incoming_shutdown(incoming, async {
                let _ = shutdown_rx.await;
            })
            .await
            .expect("test server should run");
    });

    let endpoint = format!("http://{addr}");
    let reservation_client = ReservationServiceClient::connect(endpoint.clone())
        .await
        .expect("connect test grpc reservation client");
    let clock_client = ClockServiceClient::connect(endpoint)
        .await
        .expect("connect test grpc clock client");

    (reservation_client, clock_client, shutdown_tx, handle)
}

async fn shutdown_server(shutdown_tx: oneshot::Sender<()>, handle: tokio::task::JoinHandle<()>) {
    let _ = shutdown_tx.send(());
    let _ = handle.await;
}

#[tokio::test]
async fn grpc_reserve_acquire_release_happy_path_succeeds() {
    let (mut client, _clock_client, shutdown_tx, handle) = start_test_server().await;

    let reserve = client
        .reserve(happy_path_reserve().to_request())
        .await
        .expect("reserve should succeed")
        .into_inner();
    let reserve_reservation = reserve
        .reservation
        .expect("reserve response should include reservation");
    assert!(reserve_reservation.reservation_id.starts_with("rsv-"));

    let acquire = client
        .acquire(acquire_for(&reserve_reservation.reservation_id))
        .await
        .expect("acquire should succeed")
        .into_inner();
    let acquired_reservation = acquire
        .reservation
        .expect("acquire response should include reservation");

    let release = client
        .release(release_for(&reserve_reservation.reservation_id, "unused"))
        .await
        .expect("release should succeed")
        .into_inner();
    let released_reservation = release
        .reservation
        .expect("release response should include reservation");
    assert_eq!(
        released_reservation.reservation_id,
        acquired_reservation.reservation_id
    );

    shutdown_server(shutdown_tx, handle).await;
}

#[tokio::test]
async fn grpc_invalid_order_sequences_fail_with_expected_codes() {
    let (mut client, _clock_client, shutdown_tx, handle) = start_test_server().await;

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
    let reserve_reservation = reserve
        .reservation
        .expect("reserve response should include reservation");

    let release_err = client
        .release(ReleaseRequest {
            reservation_id: reserve_reservation.reservation_id.clone(),
        })
        .await
        .expect_err("release before acquire should fail");
    assert_eq!(release_err.code(), Code::FailedPrecondition);

    let acquire = client
        .acquire(acquire_for(&reserve_reservation.reservation_id))
        .await
        .expect("first acquire should succeed")
        .into_inner();

    let acquired_reservation = acquire
        .reservation
        .expect("acquire response should include reservation");

    let second_acquire_err = client
        .acquire(acquire_for(&reserve_reservation.reservation_id))
        .await
        .expect_err("second acquire should fail");
    assert_eq!(second_acquire_err.code(), Code::FailedPrecondition);

    client
        .release(release_for(&reserve_reservation.reservation_id, "unused"))
        .await
        .expect("first release should succeed");

    let second_release_err = client
        .release(release_for(&acquired_reservation.reservation_id, "unused"))
        .await
        .expect_err("second release should fail");
    assert_eq!(second_release_err.code(), Code::FailedPrecondition);

    shutdown_server(shutdown_tx, handle).await;
}

#[tokio::test]
async fn grpc_overlapping_reservations_fail_with_already_exists() {
    let (mut client, _clock_client, shutdown_tx, handle) = start_test_server().await;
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

#[tokio::test]
async fn grpc_new_placeholder_rpcs_return_unimplemented() {
    let (mut client, _clock_client, shutdown_tx, handle) = start_test_server().await;

    let exchange_err = client
        .exchange(exchange_placeholder_request())
        .await
        .expect_err("exchange placeholder should return unimplemented");
    assert_eq!(exchange_err.code(), Code::Unimplemented);

    let list_err = client
        .list(list_placeholder_request())
        .await
        .expect_err("list placeholder should return unimplemented");
    assert_eq!(list_err.code(), Code::Unimplemented);

    let get_err = client
        .get(get_placeholder_request())
        .await
        .expect_err("get placeholder should return unimplemented");
    assert_eq!(get_err.code(), Code::Unimplemented);

    let delete_err = client
        .delete(delete_placeholder_request())
        .await
        .expect_err("delete placeholder should return unimplemented");
    assert_eq!(delete_err.code(), Code::Unimplemented);

    let cancel_err = client
        .cancel(cancel_placeholder_request())
        .await
        .expect_err("cancel placeholder should return unimplemented");
    assert_eq!(cancel_err.code(), Code::Unimplemented);

    let watch_err = client
        .watch(watch_placeholder_request())
        .await
        .expect_err("watch placeholder should return unimplemented");
    assert_eq!(watch_err.code(), Code::Unimplemented);

    shutdown_server(shutdown_tx, handle).await;
}

#[tokio::test]
async fn grpc_clock_placeholder_rpcs_return_unimplemented() {
    let (_client, mut clock_client, shutdown_tx, handle) = start_test_server().await;

    let get_err = clock_client
        .get(ClockGetRequest {})
        .await
        .expect_err("clock get should return unimplemented");
    assert_eq!(get_err.code(), Code::Unimplemented);

    let set_err = clock_client
        .set(ClockSetRequest { time: 1000 })
        .await
        .expect_err("clock set should return unimplemented");
    assert_eq!(set_err.code(), Code::Unimplemented);

    shutdown_server(shutdown_tx, handle).await;
}
