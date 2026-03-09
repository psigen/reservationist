mod common;

use common::scenarios::{
    acquire_for, cancel_placeholder_request, delete_placeholder_request,
    exchange_placeholder_request, get_placeholder_request, happy_path_reserve,
    list_placeholder_request, overlap_pair, release_for, watch_placeholder_request,
};
use reservationist::pb::reservationist::v1::reservation_service_server::ReservationService;
use reservationist::pb::reservationist::v1::{AcquireRequest, ReleaseRequest};
use reservationist::server::ReservationServiceImpl;
use tonic::{Code, Request};

#[tokio::test]
async fn reserve_acquire_release_happy_path_succeeds() {
    let service = ReservationServiceImpl::new();

    let reserve =
        ReservationService::reserve(&service, Request::new(happy_path_reserve().to_request()))
            .await
            .expect("reserve should succeed")
            .into_inner();
    let reserve_reservation = reserve
        .reservation
        .expect("reserve response should include reservation");
    assert!(reserve_reservation.reservation_id.starts_with("rsv-"));

    let acquire = ReservationService::acquire(
        &service,
        Request::new(acquire_for(&reserve_reservation.reservation_id)),
    )
    .await
    .expect("acquire should succeed")
    .into_inner();
    let acquired_reservation = acquire
        .reservation
        .expect("acquire response should include reservation");
    assert_eq!(
        acquired_reservation.reservation_id,
        reserve_reservation.reservation_id
    );

    let release = ReservationService::release(
        &service,
        Request::new(release_for(&reserve_reservation.reservation_id, "unused")),
    )
    .await
    .expect("release should succeed")
    .into_inner();
    let released_reservation = release
        .reservation
        .expect("release response should include reservation");
    assert_eq!(
        released_reservation.reservation_id,
        reserve_reservation.reservation_id
    );
}

#[tokio::test]
async fn acquire_without_reserve_fails_with_not_found() {
    let service = ReservationServiceImpl::new();
    let err = ReservationService::acquire(
        &service,
        Request::new(AcquireRequest {
            reservation_id: "missing".to_string(),
        }),
    )
    .await
    .expect_err("acquire should fail");

    assert_eq!(err.code(), Code::NotFound);
}

#[tokio::test]
async fn release_without_acquire_fails_with_failed_precondition() {
    let service = ReservationServiceImpl::new();

    let reserve =
        ReservationService::reserve(&service, Request::new(happy_path_reserve().to_request()))
            .await
            .expect("reserve should succeed")
            .into_inner();
    let reserve_reservation = reserve
        .reservation
        .expect("reserve response should include reservation");

    let err = ReservationService::release(
        &service,
        Request::new(ReleaseRequest {
            reservation_id: reserve_reservation.reservation_id,
        }),
    )
    .await
    .expect_err("release should fail");

    assert_eq!(err.code(), Code::FailedPrecondition);
}

#[tokio::test]
async fn acquire_twice_fails_on_second_call() {
    let service = ReservationServiceImpl::new();

    let reserve =
        ReservationService::reserve(&service, Request::new(happy_path_reserve().to_request()))
            .await
            .expect("reserve should succeed")
            .into_inner();
    let reserve_reservation = reserve
        .reservation
        .expect("reserve response should include reservation");

    ReservationService::acquire(
        &service,
        Request::new(acquire_for(&reserve_reservation.reservation_id)),
    )
    .await
    .expect("first acquire should succeed");

    let err = ReservationService::acquire(
        &service,
        Request::new(acquire_for(&reserve_reservation.reservation_id)),
    )
    .await
    .expect_err("second acquire should fail");

    assert_eq!(err.code(), Code::FailedPrecondition);
}

#[tokio::test]
async fn release_twice_fails_on_second_call() {
    let service = ReservationServiceImpl::new();

    let reserve =
        ReservationService::reserve(&service, Request::new(happy_path_reserve().to_request()))
            .await
            .expect("reserve should succeed")
            .into_inner();
    let reserve_reservation = reserve
        .reservation
        .expect("reserve response should include reservation");

    let acquire = ReservationService::acquire(
        &service,
        Request::new(acquire_for(&reserve_reservation.reservation_id)),
    )
    .await
    .expect("acquire should succeed")
    .into_inner();

    let acquired_reservation = acquire
        .reservation
        .expect("acquire response should include reservation");

    ReservationService::release(
        &service,
        Request::new(release_for(&reserve_reservation.reservation_id, "unused")),
    )
    .await
    .expect("first release should succeed");

    let err = ReservationService::release(
        &service,
        Request::new(release_for(&acquired_reservation.reservation_id, "unused")),
    )
    .await
    .expect_err("second release should fail");

    assert_eq!(err.code(), Code::FailedPrecondition);
}

#[tokio::test]
async fn overlapping_reservations_fail_with_already_exists() {
    let service = ReservationServiceImpl::new();
    let (first, second) = overlap_pair();

    ReservationService::reserve(&service, Request::new(first.to_request()))
        .await
        .expect("first reserve should succeed");

    let err = ReservationService::reserve(&service, Request::new(second.to_request()))
        .await
        .expect_err("second overlapping reserve should fail");

    assert_eq!(err.code(), Code::AlreadyExists);
}

#[tokio::test]
async fn exchange_placeholder_returns_unimplemented() {
    let service = ReservationServiceImpl::new();

    let err = ReservationService::exchange(&service, Request::new(exchange_placeholder_request()))
        .await
        .expect_err("exchange placeholder should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}

#[tokio::test]
async fn list_placeholder_returns_unimplemented() {
    let service = ReservationServiceImpl::new();

    let err = ReservationService::list(&service, Request::new(list_placeholder_request()))
        .await
        .expect_err("list placeholder should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}

#[tokio::test]
async fn get_placeholder_returns_unimplemented() {
    let service = ReservationServiceImpl::new();

    let err = ReservationService::get(&service, Request::new(get_placeholder_request()))
        .await
        .expect_err("get placeholder should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}

#[tokio::test]
async fn delete_placeholder_returns_unimplemented() {
    let service = ReservationServiceImpl::new();

    let err = ReservationService::delete(&service, Request::new(delete_placeholder_request()))
        .await
        .expect_err("delete placeholder should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}

#[tokio::test]
async fn cancel_placeholder_returns_unimplemented() {
    let service = ReservationServiceImpl::new();

    let err = ReservationService::cancel(&service, Request::new(cancel_placeholder_request()))
        .await
        .expect_err("cancel placeholder should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}

#[tokio::test]
async fn watch_placeholder_returns_unimplemented() {
    let service = ReservationServiceImpl::new();

    let err = ReservationService::watch(&service, Request::new(watch_placeholder_request()))
        .await
        .expect_err("watch placeholder should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}
