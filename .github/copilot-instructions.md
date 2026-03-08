# Project Guidelines

## Architecture
Reservationist is intended to be a spatio-temporal resource locking service.
Core product behavior from `README.md`:
- Clients reserve arbitrary resources for time durations.
- Clients acquire resources when reservation time occurs.

When implementing features, preserve these two behaviors as the primary service contract.

## Build and Test
This repository is currently in an early bootstrap state and does not yet define build, run, or test commands.

Before introducing automation, detect and follow the chosen stack's native tooling (for example, `make`, `npm`, `pytest`, or language-specific task runners) once those files exist.

## Conventions
- Do not invent architecture details that are not documented in this repository.
- Keep `README.md` aligned with implemented behavior as the codebase grows.
- Prefer small, incremental additions that establish clear module boundaries for reservation logic, time-window validation, and acquisition flow.
