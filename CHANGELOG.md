# Changelog
All notable changes to this project will be documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to a structured versioning model:

- **v0.0.x** — Minor changes (small additions, clarifications, or fixes)
- **v0.x.0** — Major changes (new capabilities, structural shifts, or phase transitions)
- **x.0.0** — Stable releases (production-ready milestones)

## [0.0.4] - 2026-04-20
### Added
- Implemented Phase 6 Task 2 deterministic normalization in `core/src/normalization/normalizer.rs` with explicit normalization/environment identity fields.
- Added mechanical entry-level normalization via `normalize_entry(entry: &LedgerEntry)` that produces read-only projections without mutating authoritative typed inputs.
- Added ledger-level normalization via `normalize_ledger(entries: &[LedgerEntry])` that preserves authoritative global entry ordering and explicit unit boundaries.
- Added explicit normalization `Result`-based projection surface constrained to mechanical typed entry/ledger projection only (no semantic validation, no repair, no authority elevation).

### Notes
- Normalization remains a derivative, non-authoritative projection surface and does not alter canonical state, replay identity, append semantics, or integrity semantics.

## [0.0.5] - 2026-04-22
### Added
- Implemented Phase 7 Task 2 deterministic execution transfer in `core/src/execution/transfer.rs` with explicit transfer identity binding via `EXECUTION_TRANSFER_VERSION`.
- Added a system-wide, compile-time `EXECUTION_ENVIRONMENT_VERSION` constant for transfer identity observability and environment-stable execution transfer behavior.
- Added mechanical `transfer_execution(current: &ExecutionState)` behavior that preserves canonical/replay/normalization identity by cloning authoritative typed execution state without mutation.
- Added fixed `ExecutionTransferError` failure classification with explicit malformed-state rejection and no repair/inference/synthesis behavior.

### Notes
- Execution transfer remains a derivative, non-authoritative surface with atomic success visibility and no scheduling, policy, or concurrency semantics.

## [0.0.3] - 2026-04-20
### Added
- Implemented deterministic typed ledger entry serialization in `core/src/serialization/ledger_codec.rs` using an explicit serialization version envelope and strict decoding.
- Implemented deterministic typed ledger entry deserialization with explicit failure on invalid bytes or unsupported serialization version.
- Implemented mechanical ledger history persistence in `core/src/storage/ledger_store.rs` with explicit entry boundaries, exact order preservation, and non-repairing load failure behavior.
- Implemented atomic save behavior via write-then-rename and durability sync steps before authoritative visibility.
- Established a deterministic persisted ledger container format (`AJENTIC_LEDGER_V1`) with per-entry length framing.

### Notes
- Persistence and serialization remain non-authoritative surfaces; replay over typed entries remains the sole identity verifier.
- Task 2 behavior is mechanical only and does not alter ledger append/replay/integrity semantics.

## [0.0.2] - 2026-04-20
### Added
- Established Phase 5 scaffolding for persistence and serialization, including new directories:
  - `core/src/storage/`
  - `core/src/serialization/`
  - `tests/persistence/`, `tests/serialization/`, `tests/replay_identity/`
- Added authoritative Phase 5 contract documents:
  - `STORAGE_CONTRACT.md`
  - `SERIALIZATION_RULES.md`
  - `PERSISTENCE_RULES.md`
  - `PHASE_BOUNDARY_RULES.md`
- Defined cross-run identity preservation as the governing success condition for persistence:
  - `replay(entries) == replay(load(save(entries)))`
- Introduced execution determinism, atomicity visibility, non-repair failure semantics, and version authority rules as binding invariants.
- Formalized Phase 5 as a membrane-crossing phase with strict authority preservation and non-authoritative storage/serialization surfaces.

### Notes
This entry reflects **specification and boundary definition only**.  
No persistence or serialization behavior has been implemented yet.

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
