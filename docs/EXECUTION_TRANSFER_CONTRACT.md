# EXECUTION_TRANSFER_CONTRACT.md

## 1. Purpose

This document defines the authoritative execution-transfer contract for AJENTIC Phase 7 Task 1.

Execution transfer is the next membrane-crossing feature after Phase 6 normalization and is strictly mechanical.

Execution transfer exists only to move active execution control between already-authoritative typed execution states inside the deterministic harness.

## 2. Formal Definition Rule

Execution transfer is the deterministic reassignment of the active execution context from one authoritative execution state to another without altering state content.

Execution transfer does not change state ownership, lifecycle status, resource authority, or policy meaning.

## 3. Scope

This contract defines:

- authoritative execution-transfer rules
- deterministic transfer identity requirements
- required invariants
- required failure behavior
- non-authoritative surfaces
- frozen boundaries inherited from Phases 1 through 6
- phase-stable constraints that future phases must not weaken

This contract does not define:

- implementation details
- scheduling policy
- prioritization policy
- fairness behavior
- concurrency semantics
- inference behavior
- repair behavior
- synthesis behavior

## 4. Authority Chain Preservation Rule

Execution transfer is subordinate to the existing authority chain:

- typed canonical state remains authoritative system state
- typed ledger entries remain authoritative execution history
- replay remains authoritative replay verifier
- persistence and serialization remain derivative
- normalization remains derivative
- execution transfer remains derivative and non-authoritative

Execution transfer must not become a new authority surface.

## 5. Transfer Identity Boundary Rule

Transfer identity is defined solely by authoritative typed execution state and the declared transfer version.

For identity comparison, transfer identity includes:

- authoritative typed pre-transfer execution state
- authoritative typed post-transfer execution state
- declared transfer version identifier
- declared system-wide execution environment version identifier

No non-authoritative metadata may redefine transfer identity.

## 6. Execution-Transfer Version Identifier Rule

Execution transfer MUST use an explicit transfer version identifier.

The authoritative Phase 7 contract identifier is:

- `EXECUTION_TRANSFER_VERSION = "phase7.transfer.v1"`

Transfer version changes are required for any transfer-rule change that alters transfer identity or transfer-visible output.

## 7. Environment Stability and Identity Rule

Execution transfer MUST be deterministic under a declared execution environment.

The environment version MUST:

- be a compile-time constant
- be defined once system-wide
- be identity-relevant for transfer equivalence

The authoritative Phase 7 environment identifier name is:

- `EXECUTION_ENVIRONMENT_VERSION` (system-wide compile-time constant)

## 8. Non-Authoritative Metadata Rule

Transfer metadata is non-authoritative.

Transfer metadata must not:

- alter typed authority
- alter canonical identity
- alter replay identity
- alter normalization identity
- become required to reconstruct authoritative state
- become required to validate replay correctness

## 9. No-Policy / No-Semantics / No-Inference Rule

Execution transfer MUST NOT:

- introduce scheduling
- introduce prioritization
- introduce fairness behavior
- introduce concurrency semantics
- semantically interpret execution state
- infer missing values
- repair malformed values
- synthesize substitute values

Execution transfer is mechanical reassignment only.

## 10. Determinism Rule

For identical authoritative typed pre-transfer state under the same transfer version and the same environment version, execution transfer MUST produce identical post-transfer authoritative state and identical transfer-visible outcomes.

Transfer behavior must not vary based on runtime timing, host-local nondeterminism, process-local nondeterminism, random input, or heuristic interpretation.

## 11. No Feedback Rule

Execution transfer MUST NOT feed back into replay, canonical state, or normalization.

Execution transfer results must not:

- modify replay semantics
- modify replay identity
- modify canonical identity rules
- modify normalization semantics
- become authoritative replay inputs
- become authoritative canonical inputs

Replay, canonical state, and normalization MUST NOT depend on execution transfer results as prerequisites for correctness or identity.

## 12. Required Invariants

The following invariants are binding for this contract:

- Deterministic Transfer Invariant
- Transfer Identity Invariant
- No-Policy Invariant
- Canonical Preservation Invariant
- Replay Preservation Invariant
- Normalization Preservation Invariant
- Ordering Preservation Invariant
- Execution Determinism Invariant
- Environment Stability Rule
- System-Wide Environment Version Rule
- Version Binding Rule
- No Intermediate Visibility Rule

## 13. Required Failure Behavior

Execution transfer failure must be explicit and must preserve typed authority.

Execution transfer failure MUST NOT:

- silently repair input
- infer missing authoritative values
- transfer malformed authoritative state
- weaken canonical identity
- weaken replay identity

Transfer outputs become externally visible only after complete successful transfer.

No intermediate transfer state may be externally observable prior to transfer completion.

## 14. Frozen Boundaries and Non-Modifiable Surfaces

Execution transfer rules must preserve the Phase 6 freeze and MUST NOT modify:

- `LedgerEntry` structure
- `HarnessState` structure
- replay semantics
- append semantics
- integrity semantics
- normalization semantics
- persistence semantics
- serialization semantics

Execution transfer MUST NOT reorder execution history or ledger entries.

## 15. Future-Phase Stability Rule

Future phases may extend execution transfer only if they do not weaken this contract.

Future phases MUST NOT:

- make transfer authoritative
- reinterpret transfer as policy behavior
- introduce scheduling, prioritization, fairness, or concurrency semantics
- introduce inference, repair, or synthesis into transfer
- allow transfer feedback into replay, canonical state, or normalization
- silently alter transfer identity without explicit transfer-version governance
