# NORMALIZATION_CONTRACT.md

## 1. Purpose

This document defines the authoritative normalization contract for AJENTIC Phase 6.

Normalization is a deterministic, read-only projection of authoritative typed ledger entries and typed canonical state. Normalization exists only to produce stable derivative projections without changing meaning, authority, replay correctness, or canonical identity.

Normalization is strictly non-authoritative.

## 2. Scope

This contract governs the behavior of normalization as a derivative projection surface.

This contract defines:

- the purpose of normalization
- the authority status of normalized forms
- deterministic projection requirements
- prohibitions on semantic interpretation
- prohibitions on inference, repair, synthesis, or state transformation
- version identity requirements
- feedback prohibitions into replay or canonical state

This contract does not define:

- implementation details
- file formats
- code structure
- storage syntax
- serialization syntax
- transport syntax
- output layout details beyond authoritative invariants

## 3. Normalization Authority Rule

Normalized forms are non-authoritative.

Typed canonical state remains the only authoritative system state.
Typed ledger entries remain the authoritative execution history.
Replay remains the authoritative verifier of replay correctness.
Persistence and serialization remain derivative.
Normalization is subordinate to all authoritative typed surfaces.

Normalized output must not redefine state truth, replay truth, or canonical identity.

## 4. Purpose Rule

Normalization exists only to create deterministic, read-only projections of authoritative typed inputs.

Normalization must not:

- add meaning
- infer missing meaning
- repair malformed meaning
- transform authoritative meaning
- reinterpret authoritative meaning
- create new authority surfaces

Normalization is mechanical only.

## 5. Deterministic Projection Rule

Normalization must be deterministic under the declared execution environment.

For identical authoritative typed input under the same declared normalization version and the same declared execution environment, normalization must produce identical normalized output.

Normalization must not vary based on:

- runtime timing
- process-local state
- host-local nondeterminism
- random values
- environment-derived drift outside the declared environment
- implicit ordering drift
- nondeterministic library behavior within the declared environment

## 6. Non-Semantics Rule

Normalization must not interpret, infer, repair, or synthesize meaning.

Normalization must not:

- infer missing values
- synthesize omitted data
- repair malformed authoritative inputs silently
- reinterpret fields heuristically
- collapse distinct authoritative values into one authoritative meaning
- assign semantic conclusions to authoritative inputs

Normalization may project authoritative inputs mechanically, but it must not create semantic content.

## 7. Canonical Identity Preservation Rule

Normalization must not alter canonical identity.

Normalization must not:

- redefine typed canonical state identity
- redefine typed ledger entry identity
- redefine replay identity
- replace authoritative typed values with normalized projections
- introduce normalized projections as authoritative equivalents

Canonical identity remains defined only by authoritative typed state and authoritative typed ledger history.

## 8. Version Identifier Rule

Normalization must have an explicit normalization version identifier.

The normalization version identifier must:

- be stable under the declared execution environment
- define the identity boundary for normalization output
- remain unchanged unless normalization output semantics are explicitly changed through authorized phase governance
- be incremented whenever normalization logic changes in a way that alters normalized output

Normalization versioning must not be implicit.

## 9. Feedback Prohibition Rule

Normalization must not feed back into replay or canonical state.

Normalized outputs must not:

- modify replay inputs
- modify replay outcomes
- modify canonical state
- become required inputs to replay
- become required inputs to canonical state reconstruction
- become required to validate authoritative state

Normalization is observational only.

## 10. Input Unit Boundary Rule

Normalization must operate on explicitly defined input units and preserve unit boundaries.

If normalization is defined for an input unit, that unit must remain identifiable and mechanically preserved in the normalized projection.

Authorized unit scopes may include:

- entry-level normalization
- ledger-level normalization
- state-level normalization

Normalization must not silently merge, fragment, reorder, or reinterpret unit boundaries.

## 11. Environment Stability Rule

The declared execution environment for normalization must be explicitly versioned and treated as part of the normalization identity boundary.

Normalization output identity depends on:

- authoritative typed input
- normalization version
- declared execution environment

If the execution environment changes in a way that can alter normalized output, that change must be treated as identity-relevant.

## 12. Stability Rule

Future phases may extend normalization behavior only if they do not weaken this contract.

Future phases must not:

- make normalized forms authoritative
- allow semantic interpretation
- allow inference or repair
- allow normalization to feed back into replay
- allow normalization to alter canonical identity
- weaken deterministic projection requirements

## 13. Phase 6 Contract Summary

The following rules are binding:

- normalization is deterministic and read-only
- normalized forms are non-authoritative
- normalization must not interpret, infer, repair, or synthesize meaning
- normalization must not alter canonical identity
- normalization must be versioned explicitly
- normalization must remain stable under the declared execution environment
- normalization must not feed back into replay or canonical state
- normalization must preserve defined input unit boundaries

## 14. Normalization Trust Boundary Rule

Normalization MUST treat authoritative typed inputs as already validated by prior-phase integrity and replay mechanisms.

Normalization MUST NOT independently re-validate authoritative invariants that are guaranteed by earlier authoritative phases.

Normalization MAY validate structural conditions required for projection feasibility, including:

- input type correctness
- projection schema compatibility
- deterministic serialization feasibility
- explicit unit boundary presence

Normalization MUST fail if projection cannot be performed mechanically.

Normalization MUST NOT enforce semantic correctness, policy correctness, or cross-field logical validity that belongs to integrity, replay, or other authoritative validation surfaces.

Normalization failure conditions are limited to projection feasibility, not authoritative correctness.
