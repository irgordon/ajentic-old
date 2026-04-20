# NORMALIZATION_FAILURE_RULES.md

## 1. Purpose

This document defines the authoritative failure rules for normalization in AJENTIC Phase 6.

Normalization failure must preserve typed authority, replay correctness, canonical identity, and deterministic behavior.

## 2. General Failure Rule

Normalization failure must be explicit.

Failure must not be hidden, softened into partial success, or converted into inferred output.

Normalization must fail rather than reinterpret authoritative input.

## 3. No Silent Repair Rule

Normalization must not silently repair malformed authoritative input.

Normalization must not:

- patch missing values
- infer omitted values
- synthesize replacement data
- reinterpret malformed data as valid
- coerce invalid input into projected output
- repair unit-boundary violations silently

If input is invalid for normalization, failure must be returned explicitly.

## 4. No Inference Rule

Normalization failure handling must not infer missing authoritative meaning.

Failure must not create substitute content, fallback projections, or guessed projections.

## 5. No Malformed Normalization Rule

Malformed authoritative entries or malformed authoritative state must not be normalized into accepted output.

Malformed input must produce failure, not projection.

## 5a. Projection Feasibility Failure Rule

Normalization failure conditions are limited to projection feasibility.

Normalization MUST fail only when deterministic projection cannot be performed mechanically.

Normalization MUST NOT fail due to:

- semantic correctness violations
- policy validation failures
- cross-field logical inconsistencies
- integrity rules enforced by prior authoritative phases
- replay correctness checks

Normalization failure is permitted only when projection feasibility cannot be satisfied, including:

- structural type incompatibility
- projection schema incompatibility
- deterministic serialization infeasibility
- explicit unit boundary absence
- declared execution environment incompatibility

Normalization failure conditions are mechanical, not semantic.

## 6. Failure Authority Preservation Rule

Normalization failure must not weaken typed authority.

Failure must not:

- elevate normalized output to authority
- replace typed canonical state
- replace typed ledger entries
- change replay correctness rules
- redefine canonical identity
- redefine ledger identity

Failure preserves the existing authority chain.

## 7. Failure Replay Preservation Rule

Normalization failure must not alter replay identity or replay correctness.

Replay correctness must remain independent of normalization success or failure.

Normalization failure must not block authoritative replay from authoritative typed inputs.

## 8. Failure Visibility Rule

Normalized output becomes visible only after complete successful normalization of the entire required input set.

If normalization fails at any point:

- no partial normalized output may be treated as a successful result
- no partial normalized output may be treated as authoritative
- no partial normalized output may be fed back into canonical state or replay
- no partial normalized output may be exposed as complete

## 9. Failure Completion Rule

A normalization attempt that does not produce all required projections is a failure.

Partial production is not a valid success state.

## 10. Failure Determinism Rule

Error outcomes for identical failure conditions must be deterministic under the same normalization version and declared execution environment.

Failure behavior must not vary based on:

- timing
- host-local nondeterminism
- process-local nondeterminism
- random values
- implicit fallback paths

## 11. Failure Isolation Rule

Normalization failure must remain isolated to the normalization surface.

Failure must not:

- mutate authoritative typed state
- mutate authoritative ledger entries
- mutate replay semantics
- mutate persistence semantics
- mutate serialization semantics

## 12. Failure Non-Feedback Rule

Failure must not cause normalization to feed back into canonical state or replay through fallback behavior.

Normalization failure must not produce substitute authoritative material.

## 13. Failure Scope Isolation Rule

Normalization failure must remain confined to projection feasibility evaluation.

Normalization failure must not introduce new validation responsibilities that belong to other authoritative system phases.

Normalization MUST NOT:

- duplicate integrity validation logic
- reinterpret replay correctness conditions
- enforce policy or semantic validation rules
- create parallel validation surfaces
- redefine authoritative correctness boundaries

Normalization failure is a projection boundary condition, not a correctness judgment.

## 14. Future-Phase Failure Rule

Future phases must not weaken normalization failure rules.

Later phases must not introduce:

- automatic repair
- semantic fallback
- inferred substitute values
- authority-elevating recovery
- partial-success reinterpretation
- failure reinterpretation as degraded success

## 15. Phase 6 Failure Summary

The following rules are binding:

- normalization failure must be explicit
- silent repair is prohibited
- inference of missing values is prohibited
- malformed authoritative inputs must not be normalized
- failure conditions are limited to projection feasibility
- failure must not weaken typed authority
- failure must not alter replay identity
- normalized output becomes visible only after complete success
- partial normalization results are not valid success states
- failure behavior must be deterministic
- failure must remain isolated to the normalization surface
- normalization failure must not duplicate validation responsibilities
