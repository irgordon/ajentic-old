# Changelog
All notable changes to this project will be documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to a structured versioning model:

- **v0.0.x** — Minor changes (small additions, clarifications, or fixes)
- **v0.x.0** — Major changes (new capabilities, structural shifts, or phase transitions)
- **x.0.0** — Stable releases (production-ready milestones)

## [0.0.1] - 2026-04-20
### Added
- Introduced deterministic typed ledger replay that reconstructs harness state directly from typed ledger entries.
- Enforced the Field Consistency Rule by failing replay when `resulting_state.evidence` differs from `evidence_snapshot`.
- Enforced the Ordering Enforcement Rule by validating strict revision sequencing in provided entry order.
- Enforced the Genesis Determinism Rule with a deterministic harness-schema genesis constructor used as replay start state.
- Enforced the Replay Atomicity Rule by returning failure without exposing any partially reconstructed state.

## [0.0.0] - Initial State
### Added
- Established initial repository structure.
- Added documentation scaffolding (`docs/`, `schemas/`, `policies/`, `core/`, `tests/`, `.github/`).
- Introduced phase-gated development model.
- Added initial architectural, governance, and execution specifications.
