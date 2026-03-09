use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tonic::{Request, Response, Status};

use crate::pb::reservationist::v1::{
    AcquireRequest, AcquireResponse, CancelRequest, CancelResponse, DeleteRequest, DeleteResponse,
    ExchangeRequest, ExchangeResponse, GetRequest, GetResponse, ListRequest, ListResponse,
    ReleaseRequest, ReleaseResponse, Reservation, ReservationStatus as PbReservationStatus,
    ReserveRequest, ReserveResponse, TimeInterval, WatchRequest, WatchResponse,
    reservation_service_server::ReservationService,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum ReservationStatus {
    Reserved,
    Acquired,
    Released,
}

#[derive(Debug, Clone)]
struct ReservationRecord {
    owner_id: String,
    resource_id: String,
    start: i64,
    end: i64,
    status: ReservationStatus,
    lock_token: Option<String>,
}

#[derive(Debug, Default)]
struct ReservationState {
    reservations: HashMap<String, ReservationRecord>,
}

#[derive(Debug)]
pub struct ReservationServiceImpl {
    state: Arc<Mutex<ReservationState>>,
    reservation_counter: AtomicU64,
    lock_counter: AtomicU64,
}

impl Default for ReservationServiceImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl ReservationServiceImpl {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(ReservationState::default())),
            reservation_counter: AtomicU64::new(1),
            lock_counter: AtomicU64::new(1),
        }
    }

    fn next_reservation_id(&self) -> String {
        let id = self.reservation_counter.fetch_add(1, Ordering::SeqCst);
        format!("rsv-{id}")
    }

    fn next_lock_token(&self) -> String {
        let id = self.lock_counter.fetch_add(1, Ordering::SeqCst);
        format!("lock-{id}")
    }

    fn reservation_from_record(reservation_id: String, record: &ReservationRecord) -> Reservation {
        Reservation {
            reservation_id,
            owner_id: record.owner_id.clone(),
            resource_id: record.resource_id.clone(),
            interval: Some(TimeInterval {
                start: record.start,
                end: record.end,
            }),
            status: match record.status {
                ReservationStatus::Reserved => PbReservationStatus::Reserved as i32,
                ReservationStatus::Acquired => PbReservationStatus::Acquired as i32,
                ReservationStatus::Released => PbReservationStatus::Released as i32,
            },
        }
    }
}

fn has_time_overlap(a_start: i64, a_end: i64, b_start: i64, b_end: i64) -> bool {
    a_start < b_end && b_start < a_end
}

#[tonic::async_trait]
impl ReservationService for ReservationServiceImpl {
    async fn reserve(
        &self,
        request: Request<ReserveRequest>,
    ) -> Result<Response<ReserveResponse>, Status> {
        let req = request.into_inner();
        let interval = req
            .interval
            .ok_or_else(|| Status::invalid_argument("interval must be set"))?;

        if interval.end <= interval.start {
            return Err(Status::invalid_argument(
                "interval.end must be greater than interval.start",
            ));
        }
        if req.owner_id.trim().is_empty() {
            return Err(Status::invalid_argument("owner_id must not be empty"));
        }
        if req.resource_id.trim().is_empty() {
            return Err(Status::invalid_argument("resource_id must not be empty"));
        }

        let mut state = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?;

        let has_conflict = state.reservations.values().any(|existing| {
            existing.resource_id == req.resource_id
                && existing.status != ReservationStatus::Released
                && has_time_overlap(existing.start, existing.end, interval.start, interval.end)
        });

        if has_conflict {
            return Err(Status::already_exists(
                "overlapping reservation exists for resource",
            ));
        }

        let reservation_id = self.next_reservation_id();
        state.reservations.insert(
            reservation_id.clone(),
            ReservationRecord {
                owner_id: req.owner_id.clone(),
                resource_id: req.resource_id.clone(),
                start: interval.start,
                end: interval.end,
                status: ReservationStatus::Reserved,
                lock_token: None,
            },
        );

        let reservation = state
            .reservations
            .get(&reservation_id)
            .map(|record| Self::reservation_from_record(reservation_id.clone(), record))
            .ok_or_else(|| Status::internal("missing reservation after insert"))?;

        Ok(Response::new(ReserveResponse {
            reservation: Some(reservation),
        }))
    }

    async fn acquire(
        &self,
        request: Request<AcquireRequest>,
    ) -> Result<Response<AcquireResponse>, Status> {
        let req = request.into_inner();
        let mut state = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?;

        let reservation = state
            .reservations
            .get_mut(&req.reservation_id)
            .ok_or_else(|| Status::not_found("reservation not found"))?;

        match reservation.status {
            ReservationStatus::Reserved => {
                let lock_token = self.next_lock_token();
                reservation.status = ReservationStatus::Acquired;
                reservation.lock_token = Some(lock_token.clone());

                let response_reservation =
                    Self::reservation_from_record(req.reservation_id.clone(), reservation);

                let _ = lock_token;
                Ok(Response::new(AcquireResponse {
                    reservation: Some(response_reservation),
                }))
            }
            ReservationStatus::Acquired => Err(Status::failed_precondition(
                "reservation is already acquired",
            )),
            ReservationStatus::Released => Err(Status::failed_precondition(
                "reservation is already released",
            )),
        }
    }

    async fn release(
        &self,
        request: Request<ReleaseRequest>,
    ) -> Result<Response<ReleaseResponse>, Status> {
        let req = request.into_inner();
        let mut state = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?;

        let reservation = state
            .reservations
            .get_mut(&req.reservation_id)
            .ok_or_else(|| Status::not_found("reservation not found"))?;

        match reservation.status {
            ReservationStatus::Reserved => Err(Status::failed_precondition(
                "reservation must be acquired before release",
            )),
            ReservationStatus::Released => Err(Status::failed_precondition(
                "reservation is already released",
            )),
            ReservationStatus::Acquired => {
                let Some(_expected_token) = reservation.lock_token.as_ref() else {
                    return Err(Status::internal(
                        "missing lock token for acquired reservation",
                    ));
                };

                reservation.status = ReservationStatus::Released;
                reservation.lock_token = None;

                let response_reservation =
                    Self::reservation_from_record(req.reservation_id.clone(), reservation);

                Ok(Response::new(ReleaseResponse {
                    reservation: Some(response_reservation),
                }))
            }
        }
    }

    async fn exchange(
        &self,
        _request: Request<ExchangeRequest>,
    ) -> Result<Response<ExchangeResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Exchange"))
    }

    async fn get(&self, _request: Request<GetRequest>) -> Result<Response<GetResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Get"))
    }

    async fn list(&self, _request: Request<ListRequest>) -> Result<Response<ListResponse>, Status> {
        Err(Status::unimplemented("TODO: implement List"))
    }

    async fn cancel(
        &self,
        _request: Request<CancelRequest>,
    ) -> Result<Response<CancelResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Cancel"))
    }

    async fn delete(
        &self,
        _request: Request<DeleteRequest>,
    ) -> Result<Response<DeleteResponse>, Status> {
        Err(Status::unimplemented("TODO: implement Delete"))
    }

    type WatchStream = tokio_stream::wrappers::ReceiverStream<Result<WatchResponse, Status>>;

    async fn watch(
        &self,
        _request: Request<WatchRequest>,
    ) -> Result<Response<Self::WatchStream>, Status> {
        Err(Status::unimplemented("TODO: implement Watch"))
    }
}
