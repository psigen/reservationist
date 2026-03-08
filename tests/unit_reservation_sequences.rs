mod common;

use common::scenarios::{acquire_for, happy_path_reserve, overlap_pair, release_for};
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
    assert_eq!(reserve.status, "RESERVED");

    let acquire =
        ReservationService::acquire(&service, Request::new(acquire_for(&reserve.reservation_id)))
            .await
            .expect("acquire should succeed")
            .into_inner();
    assert_eq!(acquire.status, "ACQUIRED");
    assert!(acquire.lock_token.starts_with("lock-"));

    let release = ReservationService::release(
        &service,
        Request::new(release_for(&reserve.reservation_id, &acquire.lock_token)),
    )
    .await
    .expect("release should succeed")
    .into_inner();
    assert_eq!(release.status, "RELEASED");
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

    let err = ReservationService::release(
        &service,
        Request::new(ReleaseRequest {
            reservation_id: reserve.reservation_id,
            lock_token: "unused".to_string(),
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

    ReservationService::acquire(&service, Request::new(acquire_for(&reserve.reservation_id)))
        .await
        .expect("first acquire should succeed");

    let err =
        ReservationService::acquire(&service, Request::new(acquire_for(&reserve.reservation_id)))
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

    let acquire =
        ReservationService::acquire(&service, Request::new(acquire_for(&reserve.reservation_id)))
            .await
            .expect("acquire should succeed")
            .into_inner();

    ReservationService::release(
        &service,
        Request::new(release_for(&reserve.reservation_id, &acquire.lock_token)),
    )
    .await
    .expect("first release should succeed");

    let err = ReservationService::release(
        &service,
        Request::new(release_for(&reserve.reservation_id, &acquire.lock_token)),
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
