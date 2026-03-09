# Reservationist Concept of Operations

## Purpose

The Reservationist is a spatio-temporal resource locking service. It allow the
creation of reservations that are booked over a logical clock. These
reservations can be acquired when their time interval occurs, or if no previous
reservation exists on an interval before them.

While the reservationist can use any discrete monotonically increasing time
value, the most common representation is Linux epoch time in milliseconds.

The Reservationist is intended for ephemeral resource tracking: it maintains
reservations within a specific time window that extends a configurable period in
the future (for booking upcoming reservations) into a configurable period in the
past (after which reservations are no longer tracked).

Core service contract:

1. Clients reserve resources for time intervals.
2. Clients acquire reserved resources when they are ready to use them.
3. Clients release their acquired resources to allow other reservations to
   proceed.

Rules for creating a reservation:

- A reservation can only be made on a resource that does not have any existing
  reservations in overlapping time-slots, unless the other reservations are all
  made by the same `owner_id`.
- Time intervals represent semi-open intervals, where the start time is
  inclusive, and the end time is not inclusive.

Rules for acquiring a reservation:

- A reservation cannot be acquired if any other reservation is currently
  acquired on the same resource, unless the other reservation is owned by the
  same `owner_id`.
- A reservation cannot be acquired if any unacquired reservations exist for
  earlier time intervals, unless they are already expired or past their
  end-windows.
- If a reservation is acquired before its time window, its `interval.start` will
  be updated to reflect the current time that the acquistion occurred.
- If a reservation is already in the acquired state and the same reservation is
  acquired a second time with a valid call, the result is idempotent.

Rules for releasing a reservation:

- Only a reservation that is in the Acquired state can be released. However,
  releasing a reservation that is already released with a valid call is
  idempotent. Calling Release on a reservation in any other state than is an
  error.

Rules for exchanging reservations:

- When exchanging reservations, all reservations must be able to be acquired and
  released for the result to be returned. If any of the reservations cannot be
  modified, the entire call will fail.
- For each released or acquired reservation, they must meet the same criteria as
  necessary for the unary Release and Acquire calls.
- `released` and `acquired` repeated fields will always be ordered identically
  to the ids specified in the input request and will always have the same number
  of elements.

## API Surface

### ReservationService

Service: `reservationist.v1.ReservationService`

Unary RPCs:

1. `Reserve`
2. `Acquire`
3. `Release`
4. `Exchange`
5. `Get`
6. `List`
7. `Cancel`
8. `Delete`

Streaming RPCs:

1. `Watch` (server stream)

### ClockService

Service: `reservationist.v1.ClockService`

The ClockService manages the Reservationist's internal logical clock. This clock
is used to determine when reservations expire and when they can be acquired.

Unary RPCs:

1. `Get` — retrieve the current internal clock time.
2. `Set` — advance the internal clock to a specific time. Must be >= current
   time. Blocks until internal bookkeeping (e.g., expiration scans) completes.
   Returns an error if the Reservationist is in free-running mode.

Streaming RPCs:

1. `Update` (bidirectional stream) — incrementally advance the internal clock
   via stream messages. The response stream emits `ClockUpdateResponse` each
   time the internal clock is actually updated.

## Data Model

### Reservation

Each reservation includes:

1. `reservation_id`
2. `owner_id`
3. `resource_id`
4. `interval` (`start`, `end`)
5. `status`

### ReservationStatus

1. `UNSPECIFIED`
2. `RESERVED`
3. `ACQUIRED`
4. `RELEASED`
5. `EXPIRED`
6. `CANCELED`

## Lifecycle Model

Expected primary lifecycle:

1. `RESERVED` after `Reserve`
2. `ACQUIRED` after `Acquire`
3. `RELEASED` after `Release`. Released reservations are held for the configured
   time interval on the service, at which point they are garbage collected.

Additional lifecycle states:

1. `EXPIRED` for reservations that time out or pass validity windows. This is a
   terminal state for a reservation, it cannot be transitioned to other states.
2. `CANCELED` for reservations that are no longer needed

## Operation Semantics

### Reserve

Input: `owner_id`, `resource_id`, `interval`

Behavior:

1. Validate request fields.
2. Validate time interval (`start < end`).
3. Validate resource availability for the requested interval.
4. Create reservation atomically.

Output:

1. `ReserveResponse.reservation` with status `RESERVED`.

### Acquire

Input: `reservation_id`

Behavior:

1. Find reservation.
2. Validate caller authorization.
3. Validate state precondition for acquisition.
4. Transition reservation to `ACQUIRED` atomically.

Output:

1. `AcquireResponse.reservation` with status `ACQUIRED`.

### Release

Input: `reservation_id`

Behavior:

1. Find reservation.
2. Validate caller authorization.
3. Validate state precondition for release.
4. Transition reservation to `RELEASED` atomically.

Output:

1. `ReleaseResponse.reservation` with status `RELEASED`.

### Exchange

Input: `release_ids`, `acquire_ids`

Behavior:

1. Validate all `release_ids` are releasable by caller.
2. Validate all `acquire_ids` are acquirable by caller.
3. Perform release + acquire transitions atomically as one transaction.

Output:

1. `ExchangeResponse.released`
2. `ExchangeResponse.acquired`

### Get

Input: `reservation_id` and/or `reservation_ids`

Behavior:

1. Support single-id lookup and batch lookup.
2. Return matching reservations that exist.

Output:

1. `GetResponse.reservation` for single lookup mode.
2. `GetResponse.reservations` for batch mode.

If both `reservation_id` and `reservation_ids` are set, this function will
return an error. If neither `reservation_id` and `reservation_ids` are set, this
function will return an error. If any `reservation_id` cannot be found, this
function will return an error.

### List

Input filters:

1. Owner filters: `with_owner_id`, `with_owner_ids`
2. Resource filters: `with_resource_id`, `with_resource_ids`
3. Interval filters: `with_interval`, `with_intervals`

Behavior:

1. Return reservations matching supplied filters.
2. Apply intersection semantics for interval filters.

Output:

1. `ListResponse.reservations`

Only one version of each filter can be specified, either the singular or the
array form. If both are specified for one filter (i.e.`with_owner_id` and
`with_owner_ids`), then the call will fail.

This function will return all current reservation and does not support
pagination. Resource ID filters can be used to limit response sizes if needed.

### Cancel

Input: `reservation_id` and/or `reservation_ids`, plus optional filters
(`with_owner_id`, `with_resource_id`, `with_interval`, and their plural forms).
Also accepts a `force` flag.

Behavior:

1. Select reservations matching the provided IDs and/or filters.
2. Transition matching reservations to `CANCELED` atomically.
3. Return the canceled records.

Output:

1. `CancelResponse.canceled`

Reservations can be canceled from any state, but the `force` flag is required
for reservations that are in the `ACQUIRED` state. `CANCELED` is a terminal
state — canceled reservations cannot transition to other states. Canceled
reservations continue to appear in queries until they are garbage-collected or
explicitly deleted via the `Delete` RPC.

### Delete

Input: `reservation_id` and/or `reservation_ids`, plus optional filters
(`with_owner_id`, `with_resource_id`, `with_interval`, and their plural forms).

Behavior:

1. Select reservations matching the provided IDs and/or filters.
2. Remove matching reservations from state atomically.
3. Return the deleted records.

Output:

1. `DeleteResponse.deleted`

Reservations can be deleted from any state. When a reservation is deleted, it is
immediately removed from the Reservationist state and will no longer appear in
queries.

### Watch

Input filters:

1. Owner filters
2. Resource filters

Behavior:

1. Subscribe client to reservation change events.
2. Emit `WatchResponse` for create/update/delete events matching filters.

Output stream:

1. `WatchResponse.reservation`

`TODO`: Define watch delivery guarantees (at-most-once, at-least-once,
exactly-once).

`TODO`: Define event ordering guarantees (global ordering vs per-resource
ordering).

`TODO`: Define reconnect/resume behavior and whether cursors or sequence tokens
are supported.

## Atomicity and Consistency

Required atomic operations:

1. `Reserve`
2. `Acquire`
3. `Release`
4. `Exchange`
5. `Cancel`
6. `Delete`

Consistency expectations:

1. No partial state updates for single RPC operations.
2. Read-after-write consistency for same logical entity.

`TODO`: Define cross-node consistency model for distributed deployment (strong,
session, eventual).

## Security and Authorization

Authorization model (expected):

1. `owner_id` must map to authenticated principal.
2. Clients can only mutate reservations they are authorized to manage.

`TODO`: Specify authentication mechanism (mTLS, JWT, OAuth2, etc.).

`TODO`: Specify tenant isolation boundaries and multi-tenant keying strategy.

## Error Model

Suggested gRPC status mapping:

1. `INVALID_ARGUMENT` for malformed requests.
2. `NOT_FOUND` for missing reservation IDs.
3. `FAILED_PRECONDITION` for invalid state transitions.
4. `ALREADY_EXISTS` for overlap/conflict on reserve.
5. `PERMISSION_DENIED` for authz failures.
6. `INTERNAL` for server-side failures.

`TODO`: Define canonical error detail schema for machine-readable client
handling.

## Operational Considerations

`TODO`: Define reservation expiration scheduler behavior and scan cadence.

`TODO`: Define retention, archival, and compaction policy for historical
reservations.

`TODO`: Define SLOs (latency and availability) per RPC.

`TODO`: Define observability requirements (metrics, traces, structured logs,
audit events).

## Conformance Checklist

For implementation readiness, verify:

1. All RPCs in proto are implemented.
2. Status transitions follow documented lifecycle rules.
3. Atomicity guarantees hold under concurrency.
4. Error mappings are consistent and test-covered.
5. Watch stream behavior is deterministic per defined guarantees.

`TODO`: Add explicit conformance tests per RPC once policy placeholders are
finalized.
