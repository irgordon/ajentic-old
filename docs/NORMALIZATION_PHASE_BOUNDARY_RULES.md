# NORMALIZATION_PHASE_BOUNDARY_RULES.md

## 1. Purpose

This document defines the authoritative phase-boundary rules for normalization in AJENTIC beginning with Phase 6.

Normalization is the second membrane-crossing feature in AJENTIC. These rules ensure that normalization remains a deterministic, non-authoritative projection surface and does not weaken the deterministic spine established by earlier phases.

## 2. Scope

This document governs:

- cross-phase stability for normalization
- authority preservation across later phases
- non-authoritative surface preservation
- membrane-crossing rules for normalization
- prohibitions on normalization becoming authoritative
- prohibitions on normalization feeding back into replay or canonical state

This document does not define implementation details.

## 3. Authority Preservation Rule

Future phases must preserve the authoritative hierarchy already established.

Typed canonical state remains the only authoritative system state.
Typed ledger entries remain the authoritative execution history.
Replay remains the authoritative verifier of replay correctness.
Persistence and serialization remain derivative.
Normalization remains derivative and non-authoritative.

No later phase may invert this hierarchy through convenience, caching, indexing, summaries, or derived projections.

## 4. Normalization Non-Authority Rule

Normalization must remain non-authoritative in all later phases unless an explicit authoritative redesign says otherwise without weakening existing invariants.

Normalized forms must not become:

- authoritative state
- authoritative history
- replay truth
- canonical identity
- substitute inputs for authoritative typed surfaces

## 5. Replay Isolation Rule

Replay correctness must not depend on the existence, content, or availability of normalized outputs.

Future phases must not:

- require normalized output to execute replay
- use normalized output to validate replay truth
- use normalized output to reconstruct authoritative replay inputs
- treat normalized output as replay identity

Replay remains isolated from normalization.

## 6. Canonical Feedback Prohibition Rule

Normalization must not feed back into canonical state.

Future phases must not:

- write normalized output into canonical state as authority
- replace canonical fields with normalized projections
- validate canonical truth by normalized output equivalence
- elevate normalized summaries or indexes into authoritative state

Normalization is observational only.

## 7. Cross-Phase Stability Rule

Later phases must not retroactively weaken or reinterpret Phase 6 normalization rules.

A later phase may extend normalization behavior only if it does not:

- weaken deterministic projection rules
- weaken projection identity stability
- weaken non-authoritative status
- weaken no-semantics behavior
- weaken ordering preservation
- weaken replay isolation
- weaken canonical preservation
- weaken failure non-repair behavior

## 8. Membrane-Crossing Rule

If later phases introduce additional membrane-crossing behavior related to normalization, that behavior must preserve the deterministic spine established by earlier phases.

Such behavior must not:

- create a parallel authority surface
- redefine canonical identity
- redefine replay identity
- introduce nondeterministic projection behavior into replay-relevant logic
- weaken failure visibility rules
- weaken input unit boundary preservation

## 9. Version Governance Rule

Normalization versioning must remain explicit across future phases.

Later phases must not:

- change normalization output silently
- change normalization identity without version increment
- reinterpret previous normalized outputs as equivalent without explicit governance

Version changes that alter normalized output must remain visible and identity-relevant.

## 10. Environment Identity Rule

The declared execution environment for normalization remains part of the normalization identity boundary across later phases.

Later phases must not treat environment-sensitive output differences as equivalent unless that equivalence is explicitly defined by authoritative governance.

## 11. Non-Authoritative Surface Rule

Normalized forms are part of the broader set of derivative, non-authoritative surfaces.

Future phases must preserve the non-authoritative status of:

- normalized outputs
- normalized indexes
- normalized summaries
- normalized transport projections
- normalized diagnostic projections

Derivative normalized forms must not become authoritative through indirect dependency.

## 12. Future-Phase Modification Rule

A later phase may modify normalization behavior only when all of the following are true:

- the modification is explicitly phase-authorized
- deterministic projection is preserved
- non-authoritative status is preserved
- replay isolation is preserved
- canonical preservation is preserved
- compatibility consequences are documented
- normalization versioning is updated when output identity changes

## 13. Phase 6 Boundary Summary

The following rules are binding:

- normalization remains strictly non-authoritative
- future phases must preserve the established authority hierarchy
- normalization must not feed back into replay
- normalization must not feed back into canonical state
- later phases must not weaken deterministic projection rules
- later phases must not weaken failure or visibility rules
- version changes that alter normalized output must remain explicit
- environment identity remains part of normalization identity
