# Rust gRPC Bootstrap Plan

## Goal
Initialize this repository as a Rust gRPC service that:
- Defines a proto contract for reservation workflows.
- Uses Buf to generate Rust gRPC code from the proto definition.
- Implements a tonic-based gRPC server with placeholder handlers for:
  - `Reserve`
  - `Acquire`
  - `Release`

## Target Repository Layout

```text
.
|-- Cargo.toml
|-- build.rs
|-- buf.yaml
|-- buf.gen.yaml
|-- proto/
|   `-- reservationist/v1/reservation_service.proto
|-- src/
|   |-- pb.rs
|   |-- main.rs
|   `-- server.rs
|-- README.md
`-- PLAN.md
```

## Phase 1: Initialize Rust Crate
1. Create a binary crate in the repo root.
2. Add runtime dependencies in `Cargo.toml`:
- `tonic`
- `tokio` (features: `macros`, `rt-multi-thread`)
- `prost`
- `prost-types`
- `tracing`
- `tracing-subscriber`
3. Add build dependency:
- `tonic-build`

Notes:
- Keep versions current and mutually compatible.
- Use edition `2021` or newer.

## Phase 2: Add Proto Contract
Create `proto/reservationist/v1/reservation_service.proto`:

```proto
syntax = "proto3";

package reservationist.v1;

service ReservationService {
  rpc Reserve(ReserveRequest) returns (ReserveResponse);
  rpc Acquire(AcquireRequest) returns (AcquireResponse);
  rpc Release(ReleaseRequest) returns (ReleaseResponse);
}

message ReserveRequest {
  string resource_id = 1;
  string owner_id = 2;
  int64 start_unix_ms = 3;
  int64 end_unix_ms = 4;
}

message ReserveResponse {
  string reservation_id = 1;
  string status = 2;
}

message AcquireRequest {
  string reservation_id = 1;
}

message AcquireResponse {
  string lock_token = 1;
  string status = 2;
}

message ReleaseRequest {
  string reservation_id = 1;
  string lock_token = 2;
}

message ReleaseResponse {
  string status = 1;
}
```

Notes:
- Messages intentionally minimal to support placeholder handlers.
- Field naming uses snake_case to align with proto conventions.

## Phase 3: Configure Buf for Codegen
1. Create `buf.yaml`:

```yaml
version: v2
modules:
  - path: proto
```

2. Create `buf.gen.yaml`:

```yaml
version: v2
plugins:
  - remote: buf.build/community/neoeinstein-prost
    out: src/gen
  - remote: buf.build/community/neoeinstein-tonic
    out: src/gen
```

3. Add Docker-backed Buf helper scripts:
- `scripts/buf.sh` (generic wrapper)
- `scripts/buf-generate.sh` (code generation)
- `scripts/buf-lint.sh` (proto linting)

Script behavior:
- Uses the pinned `bufbuild/buf:1.45.0` container image.
- Mounts the repository to `/workspace`.
- Runs as the current host UID/GID to avoid root-owned generated files.

Notes:
- Keep generated code checked in or generated during build; choose one policy and document it.
- Docker must be available locally for these scripts.

## Phase 4: Wire Rust Build and Generated Code
Choose one generation strategy and keep it consistent.

Option A (preferred for reproducibility): run Buf before `cargo build`.
1. Generate code into `src/gen` with `./scripts/buf-generate.sh`.
2. In Rust source, include generated modules from `src/gen` through `src/pb.rs`.

Option B: use `build.rs` with `tonic-build` directly.
1. Skip Buf-generated Rust output.
2. Compile proto in `build.rs` using `tonic_build::configure()`.

Decision for this repo:
- Use Buf as the source of codegen orchestration.
- Keep `build.rs` minimal or omitted if Buf generation is done externally.

## Phase 5: Implement tonic Server Skeleton
Create `src/server.rs` with:
1. A service struct, for example `ReservationServiceImpl`.
2. `#[tonic::async_trait]` implementation of generated trait.
3. Placeholder behavior:
- `Reserve`: return `UNIMPLEMENTED` or a temporary success placeholder.
- `Acquire`: return `UNIMPLEMENTED` or placeholder.
- `Release`: return `UNIMPLEMENTED` or placeholder.

Create `src/main.rs` with:
1. Logging initialization via `tracing_subscriber`.
2. Bind address parsing (default `127.0.0.1:50051`).
3. Start tonic transport server with generated `ReservationServiceServer`.

Implementation guidance:
- Prefer explicit `Status::unimplemented("TODO")` for unfinished handlers.
- Keep business logic out of transport layer from day one.

## Phase 6: Developer Workflow
Add simple commands to README:
1. Lint proto: `./scripts/buf-lint.sh`
2. Generate code: `./scripts/buf-generate.sh`
3. Run server: `cargo run`
4. Lint: `cargo clippy --all-targets --all-features`
5. Test: `cargo test`

Optional helper targets:
- `Makefile` targets: `generate`, `run`, `lint`, `test`

## Phase 7: Verification Checklist
1. `./scripts/buf-lint.sh` passes.
2. `./scripts/buf-generate.sh` creates expected Rust files.
3. `cargo check` passes.
4. `cargo run` starts server without panic.
5. gRPC reflection or a client call confirms service is reachable.
6. Calling `Reserve`, `Acquire`, and `Release` returns expected placeholder responses.

## Phase 8: Follow-on Implementation Steps
1. Add domain module boundaries:
- Reservation validation
- Time-window conflict detection
- Acquisition state transitions
2. Introduce persistence abstraction (in-memory first, DB later).
3. Add integration tests for temporal edge cases.
4. Add API error mapping from domain errors to gRPC status codes.

## Risks and Mitigations
1. Risk: Buf plugin mismatch with Rust crate versions.
- Mitigation: pin versions and document upgrade path.
2. Risk: Divergence between generated code and committed artifacts.
- Mitigation: enforce generation in CI.
3. Risk: Implementing business logic inside gRPC handlers.
- Mitigation: keep transport and domain modules separate early.

## Definition of Done
This plan is complete when the repository contains:
1. A proto-defined `ReservationService` with `Reserve`, `Acquire`, `Release` RPCs.
2. Buf configuration that generates Rust gRPC code with no linting or formatting issues.
3. A compilable tonic server implementing the generated service trait with no linting or formatting issues.
4. Placeholder handler implementations for all three RPCs.
5. Updated README developer commands for generate/build/run/test.
