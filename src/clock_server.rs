use std::sync::atomic::AtomicI64;
use std::sync::Arc;

use tonic::{Request, Response, Status};

use crate::pb::reservationist::v1::{
    ClockGetRequest, ClockGetResponse, ClockSetRequest, ClockSetResponse, ClockUpdateRequest,
    ClockUpdateResponse,
    clock_service_server::ClockService,
};

#[derive(Debug)]
pub struct ClockServiceImpl {
    #[allow(dead_code)]
    current_time: Arc<AtomicI64>,
}

impl Default for ClockServiceImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl ClockServiceImpl {
    pub fn new() -> Self {
        Self {
            current_time: Arc::new(AtomicI64::new(0)),
        }
    }
}

#[tonic::async_trait]
impl ClockService for ClockServiceImpl {
    async fn get(
        &self,
        _request: Request<ClockGetRequest>,
    ) -> Result<Response<ClockGetResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Clock.Get"))
    }

    async fn set(
        &self,
        _request: Request<ClockSetRequest>,
    ) -> Result<Response<ClockSetResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Clock.Set"))
    }

    type UpdateStream = tokio_stream::wrappers::ReceiverStream<Result<ClockUpdateResponse, Status>>;

    async fn update(
        &self,
        _request: Request<tonic::Streaming<ClockUpdateRequest>>,
    ) -> Result<Response<Self::UpdateStream>, Status> {
        Err(Status::unimplemented("TODO: implement Clock.Update"))
    }
}
