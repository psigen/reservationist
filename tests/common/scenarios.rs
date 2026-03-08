use reservationist::pb::reservationist::v1::{AcquireRequest, ReleaseRequest, ReserveRequest};

#[derive(Clone, Debug)]
pub struct ReserveInput {
    pub resource_id: &'static str,
    pub owner_id: &'static str,
    pub start_unix_ms: i64,
    pub end_unix_ms: i64,
}

impl ReserveInput {
    pub fn to_request(&self) -> ReserveRequest {
        ReserveRequest {
            resource_id: self.resource_id.to_string(),
            owner_id: self.owner_id.to_string(),
            start_unix_ms: self.start_unix_ms,
            end_unix_ms: self.end_unix_ms,
        }
    }
}

pub fn happy_path_reserve() -> ReserveInput {
    ReserveInput {
        resource_id: "resource-A",
        owner_id: "owner-1",
        start_unix_ms: 1_700_000_000_000,
        end_unix_ms: 1_700_000_060_000,
    }
}

pub fn overlap_pair() -> (ReserveInput, ReserveInput) {
    (
        ReserveInput {
            resource_id: "resource-overlap",
            owner_id: "owner-A",
            start_unix_ms: 1_700_000_000_000,
            end_unix_ms: 1_700_000_060_000,
        },
        ReserveInput {
            resource_id: "resource-overlap",
            owner_id: "owner-B",
            start_unix_ms: 1_700_000_030_000,
            end_unix_ms: 1_700_000_090_000,
        },
    )
}

pub fn acquire_for(reservation_id: &str) -> AcquireRequest {
    AcquireRequest {
        reservation_id: reservation_id.to_string(),
    }
}

pub fn release_for(reservation_id: &str, lock_token: &str) -> ReleaseRequest {
    ReleaseRequest {
        reservation_id: reservation_id.to_string(),
        lock_token: lock_token.to_string(),
    }
}
