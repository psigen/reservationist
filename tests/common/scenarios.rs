#![allow(dead_code)]

use reservationist::pb::reservationist::v1::{
    AcquireRequest, CancelRequest, DeleteRequest, ExchangeRequest, GetRequest, ListRequest,
    ReleaseRequest, ReserveRequest, TimeInterval, WatchRequest,
};

#[derive(Clone, Debug)]
pub struct ReserveInput {
    pub resource_id: &'static str,
    pub owner_id: &'static str,
    pub start: i64,
    pub end: i64,
}

impl ReserveInput {
    pub fn to_request(&self) -> ReserveRequest {
        ReserveRequest {
            resource_id: self.resource_id.to_string(),
            owner_id: self.owner_id.to_string(),
            interval: Some(TimeInterval {
                start: self.start,
                end: self.end,
            }),
        }
    }
}

pub fn happy_path_reserve() -> ReserveInput {
    ReserveInput {
        resource_id: "resource-A",
        owner_id: "owner-1",
        start: 1_700_000_000_000,
        end: 1_700_000_060_000,
    }
}

pub fn overlap_pair() -> (ReserveInput, ReserveInput) {
    (
        ReserveInput {
            resource_id: "resource-overlap",
            owner_id: "owner-A",
            start: 1_700_000_000_000,
            end: 1_700_000_060_000,
        },
        ReserveInput {
            resource_id: "resource-overlap",
            owner_id: "owner-B",
            start: 1_700_000_030_000,
            end: 1_700_000_090_000,
        },
    )
}

pub fn acquire_for(reservation_id: &str) -> AcquireRequest {
    AcquireRequest {
        reservation_id: reservation_id.to_string(),
    }
}

pub fn release_for(reservation_id: &str, lock_token: &str) -> ReleaseRequest {
    let _ = lock_token;
    ReleaseRequest {
        reservation_id: reservation_id.to_string(),
    }
}

pub fn exchange_placeholder_request() -> ExchangeRequest {
    ExchangeRequest {
        release_ids: vec![],
        acquire_ids: vec![],
    }
}

pub fn list_placeholder_request() -> ListRequest {
    ListRequest {
        with_owner_id: String::new(),
        with_owner_ids: vec![],
        with_resource_id: String::new(),
        with_resource_ids: vec![],
        with_interval: None,
        with_intervals: vec![],
    }
}

pub fn get_placeholder_request() -> GetRequest {
    GetRequest {
        reservation_id: String::new(),
        reservation_ids: vec![],
    }
}

pub fn delete_placeholder_request() -> DeleteRequest {
    DeleteRequest {
        reservation_id: String::new(),
        reservation_ids: vec![],
        with_owner_id: String::new(),
        with_owner_ids: vec![],
        with_resource_id: String::new(),
        with_resource_ids: vec![],
        with_interval: None,
        with_intervals: vec![],
    }
}

pub fn cancel_placeholder_request() -> CancelRequest {
    CancelRequest {
        reservation_id: String::new(),
        reservation_ids: vec![],
        with_owner_id: String::new(),
        with_owner_ids: vec![],
        with_resource_id: String::new(),
        with_resource_ids: vec![],
        with_interval: None,
        with_intervals: vec![],
        force: false,
    }
}

pub fn watch_placeholder_request() -> WatchRequest {
    WatchRequest {
        with_owner_id: String::new(),
        with_owner_ids: vec![],
        with_resource_id: String::new(),
        with_resource_ids: vec![],
    }
}
