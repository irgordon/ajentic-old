# PHASE_BOUNDARY_RULES.md

## 1. Purpose

This document defines the authoritative cross-phase boundary rules for AJENTIC beginning with Phase 5.

Phase 5 is the first membrane-crossing phase. It introduces cross-run persistence while preserving the authority and determinism established in earlier phases. These rules exist to prevent later phases from weakening or reinterpreting the deterministic spine established by Phases 1 through 5.

## 2. Scope

This document governs:

- cross-phase invariants
- authority preservation across phases
- non-authoritative surfaces
- phase-stable rules that must not be weakened
- membrane-crossing features such as persistence, serialization, normalization, and later external interfaces

This document does not define implementation details.

## 3. Authoritative Representation Rule

Typed canonical state is the only authoritative representation of system state.

Typed ledger entries are the authoritative representation of recorded execution history.

All other forms are derivative unless an authoritative later-phase document explicitly defines a bounded exception without weakening replay correctness or canonical identity.

Derivative forms include, but are not limited to:

- serialized forms
- persisted forms
- normalized forms
- digests
- caches
- transport representations
- exported representations

Derivative forms must not become authoritative through implementation convenience.

## 4. Authority Preservation Rule

Future phases must preserve the authority chain established by earlier phases.

The planner remains non-authoritative.
The harness remains the system of record.
Typed canonical state remains authoritative state.
Typed ledger entries remain authoritative recorded history.
Replay remains reconstructive and typed-only.
Storage, serialization, and normalization remain subordinate unless a later bounded rule explicitly says otherwise without weakening existing invariants.

No future phase may invert this chain.

## 5. Cross-Phase Stability Rule

Later phases must not retroactively alter the meaning of earlier authoritative rules.

A later phase may extend behavior only if it does not:

- weaken existing invariants
- reinterpret earlier authority surfaces
- redefine replay correctness
- redefine canonical identity
- make derivative forms authoritative
- introduce nondeterministic behavior into replay-relevant surfaces

Extensions must preserve earlier semantics unless an authoritative phase transition explicitly replaces them and documents the compatibility consequences.

## 6. Phase Boundary Invariant

Future phases must not weaken or reinterpret Phase 5 rules.

In particular, future phases must not weaken:

- identity preservation
- deterministic encoding and decoding
- exact ordering preservation
- atomic failure behavior
- typed-only authority
- replay as the sole verifier of cross-run persistence correctness

These rules are phase-stable unless explicitly superseded by an authoritative cross-phase redesign that preserves determinism and authority semantics.

## 7. Non-Authoritative Surface Rule

The following surfaces are non-authoritative by default:

- persisted data
- serialized data
- normalized data
- digests
- indexes
- caches
- summaries
- exported transport forms
- diagnostics derived from authoritative state

These surfaces may support the system mechanically, but they must not define state truth, replay truth, or canonical identity.

## 8. Membrane-Crossing Rule

When a phase introduces a membrane-crossing feature, that feature must preserve the existing deterministic spine rather than redefine it.

A membrane-crossing feature must not:

- create a parallel authority surface
- redefine canonical identity
- redefine replay correctness
- introduce nondeterministic metadata into replay-relevant behavior
- expose partial authoritative state on failure
- weaken prior phase guarantees

Persistence is the first such feature. Later examples may include normalization, external interfaces, or escalation transport.

## 9. Failure Preservation Rule

Failure must preserve authority.

If a later-phase feature fails, the system must not respond by:

- elevating derivative forms to authority
- inferring missing authoritative values
- repairing authoritative history silently
- accepting partial replay-relevant state as success
- weakening typed equality or replay identity requirements

Failure is preferable to authority drift.

## 10. Future-Phase Modification Rule

Future phases may modify behavior only when all of the following are true:

- the new behavior is explicitly phase-authorized
- the authority chain remains intact
- replay-relevant determinism is preserved
- non-authoritative surfaces remain subordinate
- compatibility impact is documented
- earlier invariants are preserved or explicitly superseded by authoritative rule

No future phase may introduce convenience mechanisms that silently change governance semantics.

## 11. Phase 5 Boundary Summary

The following rules are binding:

- typed canonical state is the only authoritative system state
- typed ledger entries are the authoritative execution history
- derivative forms remain non-authoritative
- future phases must preserve authority and determinism
- later phases must not reinterpret earlier rules silently
- membrane-crossing features must preserve the deterministic spine
- failure must preserve authority rather than weaken it
