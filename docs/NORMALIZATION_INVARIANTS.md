# NORMALIZATION_INVARIANTS.md

## 1. Purpose

This document defines the authoritative invariants that normalization must satisfy in AJENTIC Phase 6.

These invariants govern normalization correctness as a deterministic, non-authoritative projection surface.

Normalization invariants are mechanical, observable, and enforceable. Compliance must be determinable without interpretive judgment.

## 2. Deterministic Projection Invariant

For identical authoritative typed input under the same normalization version and the same declared execution environment, normalization must produce identical normalized output.

This invariant is binding.

## 3. Projection Identity Invariant

For an identical input set under the same normalization version and the same declared execution environment, normalization must produce identical normalized output across runs.

Projection identity must remain stable across runs unless normalization version or environment identity changes explicitly.

## 4. Normalization Version Invariant

Any change to normalization logic that alters normalized output must require an explicit normalization version increment.

A normalization output change without a corresponding version change is invalid.

## 5. Non-Authority Invariant

Normalized forms must not become authoritative.

Normalization output must not:

- redefine canonical state identity
- redefine ledger identity
- redefine replay identity
- serve as authoritative state
- serve as authoritative history

Normalized output remains derivative.

## 6. No-Semantics Invariant

Normalization must not interpret, infer, repair, or synthesize meaning.

Normalization correctness is mechanical, not semantic.

If authoritative input is incomplete, malformed, or invalid for normalization, normalization must fail rather than infer or repair.

## 7. Ordering Preservation Invariant

Normalization must preserve ledger entry order exactly.

If authoritative input contains an ordered ledger sequence, normalization must preserve the global authoritative order of that sequence.

Normalization must not:

- reorder entries
- sort entries
- partition entries into derived orderings that change global order
- collapse or merge entry order identity

## 8. Ordering Identity Constraint

Normalization MUST NOT introduce secondary or derived ordering dimensions that alter, compete with, or supplement the authoritative global ordering of ledger entries.

Normalization must not create parallel sequencing constructs that could function as alternative identity axes for ledger entries.

Any derived grouping, indexing, labeling, or categorization mechanism must remain strictly subordinate to the authoritative global ordering.

## 9. Canonical Preservation Invariant

Normalization must not alter typed canonical state.

Canonical state must remain identical before and after normalization.

Normalization must not:

- mutate canonical fields
- reinterpret canonical fields
- replace canonical values
- derive substitute canonical representations

## 10. Replay Preservation Invariant

Normalization must not alter replay results.

Replay correctness must not change because normalization exists, succeeds, fails, or is absent.

Normalization must not be a precondition for replay correctness.

## 11. Failure Non-Repair Invariant

Normalization must not repair, infer, or synthesize missing authoritative data.

If authoritative input cannot be normalized under the current contract, normalization must fail explicitly.

## 12. Failure Visibility Invariant

Normalization results become visible only after complete successful normalization of the full required input set.

Partial normalized output must not be treated as a successful authoritative or valid result.

## 12a. Projection Feasibility Constraint

Normalization failure conditions are limited to projection feasibility.

Normalization MUST NOT fail due to semantic validity, policy correctness, logical consistency, or integrity rules enforced by prior authoritative phases.

Normalization failure is permitted only when deterministic projection cannot be performed mechanically.

Permitted projection feasibility failures include, but are not limited to:

- structural type incompatibility
- projection schema incompatibility
- deterministic serialization infeasibility
- explicit unit boundary absence
- environment incompatibility with declared normalization version

Normalization MUST NOT enforce semantic or integrity correctness rules already guaranteed by prior authoritative validation surfaces.

## 13. Normalization Scope Invariant

Normalization must preserve input unit boundaries.

If normalization is defined for a particular unit scope, that scope must remain explicit and mechanically preserved in output.

Normalization must not:

- merge units silently
- fragment units silently
- reinterpret unit boundaries
- introduce implicit unit transformations

## 14. Replay Isolation Invariant

Replay correctness must not depend on normalized outputs.

Replay must remain correct regardless of:

- normalized output existence
- normalized output content
- normalized output availability
- normalization success
- normalization failure

## 15. Execution Determinism Invariant

Normalization must remain stable under the declared execution environment.

If the environment changes in a way that can alter normalized output, that change is identity-relevant and must not be treated as equivalent unless explicitly governed.

## 16. Completion Invariant

Normalization is complete only when all required projections defined by the normalization contract have been successfully produced.

Partial completion is not valid completion.

## 17. Ledger-Level Completion Rule

Normalization completion for ledger-level normalization is defined only when all entries in the authoritative input ledger have been successfully normalized as one deterministic operation.

Entry-level normalization success does not constitute ledger-level normalization completion.

Partial ledger normalization is not valid completion.

Ledger-level normalization MUST produce a complete normalized ledger or an explicit failure.

## 18. Phase Boundary Invariant

Future phases must not weaken or reinterpret these invariants without explicit authoritative phase governance.

In particular, future phases must not weaken:

- deterministic projection
- projection identity stability
- versioned output identity
- non-authoritative status
- no-semantics behavior
- ordering preservation
- ordering identity constraints
- canonical preservation
- replay preservation
- failure non-repair behavior
- failure visibility
- input unit boundary preservation
- execution determinism
- ledger-level completion semantics
