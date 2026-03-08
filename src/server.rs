use tonic::{Request, Response, Status};

use crate::pb::reservationist::v1::{
    AcquireRequest, AcquireResponse, ReleaseRequest, ReleaseResponse, ReserveRequest,
    ReserveResponse, reservation_service_server::ReservationService,
};

#[derive(Debug, Default)]
pub struct ReservationServiceImpl;

#[tonic::async_trait]
impl ReservationService for ReservationServiceImpl {
    async fn reserve(
        &self,
        _request: Request<ReserveRequest>,
    ) -> Result<Response<ReserveResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Reserve"))
    }

    async fn acquire(
        &self,
        _request: Request<AcquireRequest>,
    ) -> Result<Response<AcquireResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Acquire"))
    }

    async fn release(
        &self,
        _request: Request<ReleaseRequest>,
    ) -> Result<Response<ReleaseResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Release"))
    }
}
