# PERSISTENCE_RULES.md

## 1. Purpose

This document defines the authoritative persistence rules for AJENTIC Phase 5.

Persistence exists only to preserve typed ledger history across runs without changing replay identity. Persistence is correct only when saved and loaded ledger history replays to the same authoritative typed result as the original in-memory ledger.

## 2. Scope

This document governs the persistence boundary created by saving and loading ledger history across runs.

This document defines:

- replay identity preservation requirements
- ordering preservation requirements
- atomic failure behavior
- authority relationships across persistence
- the sole correctness criterion for persistence

This document does not define:

- storage paths
- file formats
- encoding syntax
- code structure
- implementation mechanisms

## 3. Persistence Authority Rule

Persistence is non-authoritative.

Typed ledger entries remain authoritative execution history.
Typed canonical state remains the only authoritative system state.
Serialization remains derivative.
Storage remains derivative.
Replay remains the sole verifier of persistence correctness.

No persisted representation may redefine state identity or replay truth.

## 4. Identity Preservation Invariant

The following invariant is binding:

`replay(entries) == replay(load(save(entries)))`

Saving and loading must not change replay results.

This invariant governs Phase 5 success completely. If it does not hold, persistence is incorrect regardless of whether write, read, or encoding operations appear mechanically successful.

## 5. Ordering Preservation Invariant

Persistence must preserve ledger entry order exactly.

The loaded ledger must preserve:

- entry count
- entry sequence
- entry boundaries
- entry revision order
- entry typed field values

Persistence must not:

- reorder entries
- sort entries
- merge entries
- infer omitted entries
- synthesize replacement entries
- normalize ordering

## 6. Atomicity Invariant

Failure must not expose partial authoritative state.

Persistence operations must behave atomically with respect to replay-relevant visibility.

If save fails:

- no partial persisted state may be treated as a successful persisted ledger
- no partial persisted state may be accepted as replay-valid
- no partial persisted state may redefine authority

If load fails:

- no partial typed ledger may be exposed as a successful authoritative result
- no partial replay state may be exposed as a successful replay result
- no inferred recovery may substitute for failure

## 7. Replay as Sole Verifier Rule

Replay is the sole verifier of persistence correctness.

Persistence correctness is not established by:

- file existence
- successful serialization
- successful decoding
- byte equality alone
- parseability
- checksum presence
- storage completion alone

Persistence is correct only if the loaded typed ledger replays to the same authoritative typed result as the original in-memory ledger.

## 8. Non-Authoritative Surface Rule

Storage and serialization are both non-authoritative.

They may preserve typed history mechanically, but they must not:

- redefine canonical state identity
- redefine replay identity
- reinterpret typed ledger meaning
- compete with typed authority

All cross-run correctness remains grounded in typed ledger replay.

## 9. Failure Semantics

Persistence failure must be explicit, atomic, and non-repairing.

Failure must not:

- expose partial state as success
- silently repair invalid persisted content
- infer missing values
- normalize malformed content into valid history
- continue replay from partial authoritative fragments
- weaken the identity preservation invariant

Failure preserves authority by refusing invalid or partial cross-run state.

## 10. Stability Rule

Future phases must not weaken persistence rules defined in Phase 5.

Later phases may extend persistence mechanisms only if they preserve:

- replay identity
- exact ordering
- typed-only authority
- atomic failure behavior
- non-authoritative storage and serialization

Future phases must not reinterpret persistence success in any way that bypasses replay identity preservation.

## 11. Phase 5 Persistence Invariant Summary

The following rules are binding:

- saving and loading must not change replay results
- storage must preserve entry order exactly
- failure must not expose partial authoritative state
- storage and serialization are non-authoritative
- replay is the sole verifier of persistence correctness
- future phases must not weaken these rules
