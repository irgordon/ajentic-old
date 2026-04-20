# STORAGE_CONTRACT.md

## 1. Purpose

This document defines the authoritative storage contract for AJENTIC Phase 5.

Storage exists only to preserve typed ledger history across process boundaries without changing replay identity. Storage is subordinate to typed ledger entries, typed canonical state, and replay correctness. Storage is not an authority surface.

## 2. Scope

This contract governs only the storage boundary for persisted ledger history.

This contract defines:

- storage invariants
- ordering guarantees
- atomic write requirements
- failure semantics
- non-authoritative status of persisted data
- prohibited behaviors at the storage boundary

This contract does not define:

- implementation structure
- storage paths
- file naming
- encoding syntax
- serialization format details
- code layout

## 3. Storage Authority Rule

Persisted data is non-authoritative.

Typed ledger entries remain the authoritative execution history.
Typed canonical state remains the only authoritative system state.
Replay over typed ledger entries remains the sole mechanism for verifying cross-run identity.

Persisted data must not redefine, reinterpret, or supersede typed ledger authority.

## 4. Storage Layout Invariants

Whatever storage layout is introduced in later tasks, it must preserve the following invariants:

- persisted ledger history must represent a complete ordered ledger, not a reordered or inferred projection
- persisted ledger history must remain subordinate to typed ledger entries
- persisted storage must not introduce new authority surfaces
- persisted storage must not introduce derived or normalized values as authoritative state
- persisted storage must not alter entry identity, entry ordering, or replay outcome

Storage layout may be extended in later phases only if these invariants remain intact.

## 5. Ordering Guarantee

Storage must preserve ledger entry order exactly.

No persisted representation may:

- reorder entries
- sort entries
- collapse entries
- infer missing entries
- synthesize entries
- omit entries while claiming full persistence correctness

Loaded ledger entries must appear in the exact authoritative order in which they were originally appended.

## 6. Atomic Write Requirement

Persistence writes must be atomic with respect to authoritative visibility.

A persisted ledger write is valid only if the complete intended persisted ledger becomes visible as one coherent result.

Partial persisted state must not become authoritative, visible for replay, or acceptable as a successful write result.

If a write cannot complete atomically, it must fail.

## 7. Failure Semantics

Storage failure must be explicit and non-authoritative.

If storage fails:

- no partial persisted state may be treated as a successful result
- no partial persisted state may be accepted as replay-valid
- no inferred state may be substituted
- no silent repair may occur
- no canonical authority may shift from typed memory state to persisted fragments

Failure must preserve the existing authority chain.

## 8. Prohibited Storage Behaviors

The storage layer must not:

- mutate typed ledger entries
- normalize ledger entries
- infer missing values
- interpret semantic meaning
- repair invalid history
- reorder entries
- collapse equivalent entries
- attach nondeterministic metadata as replay-relevant state
- redefine canonical identity through persisted representation

Storage is mechanical only.

## 9. Cross-Run Identity Rule

Storage correctness is judged only by whether persisted ledger history can be loaded back into typed ledger entries without changing replay identity.

Storage success is not established by:

- write completion alone
- file existence alone
- byte presence alone
- parseability alone
- encoding success alone

Storage is correct only if cross-run replay identity is preserved.

## 10. Stability Rule

Future phases may extend storage behavior only if they do not weaken any rule in this contract.

Future phases must not reinterpret persisted data as authoritative state.
Future phases must not introduce storage-derived authority that competes with typed ledger entries or typed canonical state.

## 11. Phase 5 Storage Invariant Summary

The following rules are binding:

- persisted data is non-authoritative
- ledger ordering must be preserved exactly
- writes must be atomic
- failure must not expose partial authoritative state
- storage must remain mechanical
- cross-run identity preservation is the only measure of storage correctness
