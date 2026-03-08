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
