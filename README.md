# reservationist

The reservationist is a spatio-temporal resource locking service that allows
clients to reserve arbitrary resources for durations of time, then acquire those
resources when their reservation time occurs.

*See [SPEC.md](./SPEC.md) for a more technical description.*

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

## Runtime Configuration

The gRPC server bind settings are loaded with this precedence:
1. Defaults: `grpc_bind_host = "127.0.0.1"`, `grpc_bind_port = 50051`
2. Config file: `reservationist.toml` (or `RESERVATIONIST_CONFIG_FILE` path)
3. Prefixed environment variables

Supported environment variables:
- `RESERVATIONIST_GRPC_BIND_HOST`
- `RESERVATIONIST_GRPC_BIND_PORT`
- `RESERVATIONIST_CONFIG_FILE`

Example `reservationist.toml`:

```toml
grpc_bind_host = "0.0.0.0"
grpc_bind_port = 50051
```
