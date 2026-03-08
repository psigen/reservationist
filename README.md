# reservationist

The reservationist is a spatio-temporal resource locking service that allows
clients to reserve arbitrary resources for durations of time, then acquire those
resources when their reservation time occurs.

## Development Scripts

Buf does not need to be installed natively. Use Docker-backed helper scripts:
- `./scripts/buf-lint.sh`
- `./scripts/buf-generate.sh`

Requirements:
- Docker installed and running

## Bootstrap Workflow

1. Lint protobuf definitions:
	- `./scripts/buf-lint.sh`
2. Generate Rust gRPC code from proto:
	- `./scripts/buf-generate.sh`
3. Validate Rust build:
	- `cargo check`
4. Run server:
	- `cargo run`
5. Run lint and tests:
	- `cargo clippy --all-targets --all-features`
	- `cargo test`

The gRPC server listens on `127.0.0.1:50051` by default.
Set `RESERVATIONIST_ADDR` to override the bind address.
