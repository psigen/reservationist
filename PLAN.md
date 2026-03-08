# Reservationist Testing Plan

## Goal
Implement a test strategy that validates Reservationist behavior for call sequences involving:
- `Reserve`
- `Acquire`
- `Release`

The same core scenarios must be testable in two ways:
1. As fast, deterministic unit tests against service logic.
2. As integration tests over real gRPC requests against a running tonic server.

## Scope
This plan focuses on testing infrastructure and test cases, not full business-rule implementation.

Expected outcomes:
- Stable unit test harness for sequence validation.
- Stable integration test harness for end-to-end gRPC behavior.
- Shared test scenario definitions so unit and integration tests stay aligned.

## Current State
- `src/server.rs` currently returns `UNIMPLEMENTED` for all three RPCs.
- gRPC code generation is already configured via Buf scripts.
- Server startup exists in `src/main.rs`.

## Proposed Test Architecture

### 1) Separate Logic from Transport
Refactor service implementation to isolate business logic from gRPC transport concerns:
- Add a domain/state layer (for example `src/core/` or `src/domain/`).
- Keep `src/server.rs` as thin adapters that translate RPC messages to domain operations.

Why:
- Unit tests can target domain behavior directly without spinning up gRPC.
- Integration tests can verify transport mapping and real request/response behavior.

### 2) Introduce Testable In-Memory State
Add an in-memory store/state object used by the service implementation.

Requirements:
- Deterministic IDs/tokens in tests where possible.
- Clear state transitions for reservation lifecycle.
- Explicit errors for invalid call order.

Lifecycle model for tests:
- Reserved -> Acquired -> Released

## Sequence Test Matrix

### Happy-path sequences
1. `Reserve -> Acquire -> Release`
- Expect all calls to succeed.

2. `Reserve -> Acquire`
- Expect acquire success and a lock token in response.

### Invalid-order sequences
1. `Acquire` without prior `Reserve`
- Expect failure (`NOT_FOUND` or `FAILED_PRECONDITION`).

2. `Release` without prior `Acquire`
- Expect failure (`FAILED_PRECONDITION` preferred).

3. `Reserve -> Release` (without acquire)
- Expect failure.

4. `Reserve -> Acquire -> Acquire` (duplicate acquire)
- Expect second call to fail.

5. `Reserve -> Acquire -> Release -> Release` (duplicate release)
- Expect second release to fail.

### Basic contention sequence (same resource window)
1. Reservation A succeeds.
2. Overlapping Reservation B fails (or is queued/rejected based on current policy).

Note:
- If contention policy is not yet implemented, include test as `#[ignore]` with TODO and clear expected behavior.

## Phase 1: Create Unit Test Harness
1. Add test module(s), for example:
- `src/server.rs` inline tests for quick coverage, or
- `tests/unit_reservation_sequences.rs` for black-box unit-style tests through service methods.

2. Add constructor helpers for isolated state per test.

3. Test direct method calls on the service/domain layer using async tests (`#[tokio::test]`).

4. Assert both:
- Status/result codes.
- State outputs (`reservation_id`, `lock_token`, statuses) when applicable.

## Phase 2: Create gRPC Integration Harness
1. Add integration test file:
- `tests/grpc_sequences.rs`

2. Start the tonic server in-process on an ephemeral port in each test (or per test suite).

3. Use generated gRPC client (`reservation_service_client::ReservationServiceClient`) to execute real RPC calls.

4. Reuse the same sequence scenarios from the unit tests where practical.

Implementation notes:
- Use `tokio::net::TcpListener` bound to `127.0.0.1:0` to get a free port.
- Spawn server task with cancellation/shutdown to avoid leaked processes.
- Keep each test isolated with fresh state.

## Phase 3: Shared Test Scenario Definitions
Avoid drift between unit and integration tests by defining scenario steps in one place.

Approach:
- Create test-only scenario helpers (for example `tests/common/scenarios.rs`).
- Scenario helper provides ordered steps and expected outcomes.
- Unit tests execute scenarios against direct service API.
- Integration tests execute the same scenarios via gRPC client calls.

## Phase 4: Error and Status Contract
Define and document consistent mappings from domain errors to gRPC status codes.

Initial mapping target:
- Unknown reservation -> `NOT_FOUND`
- Invalid call order -> `FAILED_PRECONDITION`
- Conflict/overlap -> `ALREADY_EXISTS` or `RESOURCE_EXHAUSTED` (choose one and standardize)
- Internal failures -> `INTERNAL`

Tests must assert these status codes explicitly.

## Phase 5: CI and Command Workflow
1. Ensure `cargo test` runs both unit and integration tests.
2. Keep proto generation and lint checks as prerequisites in CI:
- `./scripts/buf-lint.sh`
- `./scripts/buf-generate.sh`
3. Add a CI sequence:
- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test`

## Verification Checklist
1. Unit tests cover all listed sequence categories.
2. Integration tests cover the same critical sequences over gRPC.
3. Tests pass reliably when run repeatedly (`cargo test` multiple times).
4. No leaked background server tasks from integration tests.
5. Error-to-status mappings are tested and documented.

## Risks and Mitigations
1. Risk: Flaky integration tests due to fixed ports.
- Mitigation: use ephemeral ports and deterministic startup synchronization.

2. Risk: Unit/integration scenario drift.
- Mitigation: shared scenario helper definitions and common expected results.

3. Risk: Tight coupling to placeholder responses while implementation evolves.
- Mitigation: assert stable behavior contract (status codes + sequence rules), not incidental strings.

## Definition of Done
This plan is complete when:
1. Unit tests exist for `Reserve`/`Acquire`/`Release` sequences, including invalid ordering.
2. Integration tests execute sequence flows via gRPC client against running server instances.
3. Test runs are deterministic and reliable in local and CI runs.
4. Error/status expectations are codified and verified by tests.
