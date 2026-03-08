use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tonic::{Request, Response, Status};

use crate::pb::reservationist::v1::{
    AcquireRequest, AcquireResponse, ReleaseRequest, ReleaseResponse, ReserveRequest,
    ReserveResponse, reservation_service_server::ReservationService,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum ReservationStatus {
    Reserved,
    Acquired,
    Released,
}

#[derive(Debug, Clone)]
struct ReservationRecord {
    resource_id: String,
    start_unix_ms: i64,
    end_unix_ms: i64,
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
        if req.end_unix_ms <= req.start_unix_ms {
            return Err(Status::invalid_argument(
                "end_unix_ms must be greater than start_unix_ms",
            ));
        }
        if req.owner_id.trim().is_empty() {
            return Err(Status::invalid_argument("owner_id must not be empty"));
        }

        let mut state = self
            .state
            .lock()
            .map_err(|_| Status::internal("state lock poisoned"))?;

        let has_conflict = state.reservations.values().any(|existing| {
            existing.resource_id == req.resource_id
                && existing.status != ReservationStatus::Released
                && has_time_overlap(
                    existing.start_unix_ms,
                    existing.end_unix_ms,
                    req.start_unix_ms,
                    req.end_unix_ms,
                )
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
                resource_id: req.resource_id,
                start_unix_ms: req.start_unix_ms,
                end_unix_ms: req.end_unix_ms,
                status: ReservationStatus::Reserved,
                lock_token: None,
            },
        );

        Ok(Response::new(ReserveResponse {
            reservation_id,
            status: "RESERVED".to_string(),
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

                Ok(Response::new(AcquireResponse {
                    lock_token,
                    status: "ACQUIRED".to_string(),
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
                let Some(expected_token) = reservation.lock_token.as_ref() else {
                    return Err(Status::internal(
                        "missing lock token for acquired reservation",
                    ));
                };

                if expected_token != &req.lock_token {
                    return Err(Status::failed_precondition("invalid lock token"));
                }

                reservation.status = ReservationStatus::Released;
                reservation.lock_token = None;

                Ok(Response::new(ReleaseResponse {
                    status: "RELEASED".to_string(),
                }))
            }
        }
    }
}
