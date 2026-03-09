mod common;

use reservationist::clock_server::ClockServiceImpl;
use reservationist::pb::reservationist::v1::{
    ClockGetRequest, ClockSetRequest,
    clock_service_server::ClockService,
};
use tonic::{Code, Request};

#[tokio::test]
async fn clock_get_placeholder_returns_unimplemented() {
    let service = ClockServiceImpl::new();

    let err = ClockService::get(&service, Request::new(ClockGetRequest {}))
        .await
        .expect_err("clock get should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}

#[tokio::test]
async fn clock_set_placeholder_returns_unimplemented() {
    let service = ClockServiceImpl::new();

    let err = ClockService::set(
        &service,
        Request::new(ClockSetRequest { time: 1000 }),
    )
    .await
    .expect_err("clock set should return unimplemented");

    assert_eq!(err.code(), Code::Unimplemented);
}

// Note: Clock.Update is a bidi streaming RPC and requires tonic::Streaming,
// which cannot be constructed directly in unit tests. It is tested via the
// gRPC integration tests instead.
