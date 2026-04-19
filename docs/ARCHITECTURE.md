# ARCHITECTURE

## AJENTIC Architecture
1. Purpose

AJENTIC is a deterministic governance interface for language-model-driven software work. It defines the bounded control surface between a planner and a computer environment. The system is designed so that planner capability does not determine system reliability. Reliability is produced by harness-governed perception, explicit request structure, deterministic execution, and machine-verifiable state transitions.

AJENTIC is not an autonomous agent system. The planner is not the system. The harness is the system. The ledger is the memory of the system. Replay is the proof that the system behaved correctly.

2. Architectural Core

AJENTIC is organized around four distinct roles:

Planner: proposes one protocol-bound action at a time.
Harness: owns canonical state and governs planner-visible reality.
Executor: performs mechanical operations under harness authorization.
Verifier: produces machine-readable validation outcomes within declared scope.

These roles may share implementation boundaries in a repository, but their responsibilities are distinct and must not be collapsed semantically.

3. Authority Model

Authority flows downward from contracts and policy into execution:

Contracts define the legal shapes of requests, state, verifier results, and state packets.
Policy defines the allowed operating envelope.
The harness interprets contracts and policy into controlled execution.
The executor performs authorized mechanical actions only.
The verifier reports deterministic outcomes within bounded capability.
The planner consumes reduced state and proposes the next request.

The planner has no direct authority over canonical state, repository mutation, validation outcomes, or replay identity.

3.1 Executor Boundary

The executor performs only mechanical, non-semantic operations under harness authorization.

Mechanical operations include bounded file access, bounded search, transactional edit application, and deterministic verifier invocation as explicitly authorized by the harness.

The executor:

must not infer planner intent
must not interpret semantic correctness
must not mutate canonical state
must not expand tool authority beyond harness-issued instructions
must not read canonical state except through harness-issued instructions and bounded execution inputs

If the executor and harness share implementation surfaces, the semantic boundary still applies.

4. Control Model

AJENTIC enforces three system properties:

constrained perception
deterministic execution
auditable state transitions

These properties are coupled.

Constrained perception prevents the planner from treating the environment as an unrestricted reasoning substrate. Deterministic execution ensures the same authorized action under the same state produces the same transition result. Auditable state transitions ensure the system can later prove what occurred and in what order.

5. Canonical State

The harness owns canonical state. Canonical state is planner-external and is the authoritative representation of task progress.

Canonical state includes, at minimum:

task identity
revision number
current focus window
bounded hypotheses
bounded evidence
recent actions
budgets
verification status

The planner never mutates canonical state directly. All state change occurs through accepted requests processed by the harness.

5.1 Canonical Identity Rule

Canonical identity is defined solely by the typed fields of harness state.

Derived, normalized, serialized, cached, or transport-oriented forms must not redefine canonical identity. A later phase may introduce derivative representations for persistence, comparison, export, or digesting, but those representations remain subordinate unless an authoritative document explicitly re-scopes a bounded surface.

5.2 Phase-Stable State Rule

Fields that participate in canonical state identity must remain deterministic and phase-stable unless an authoritative phase transition explicitly changes the schema and corresponding replay rules.

New fields may be added only when all of the following are true:

the field is explicitly authorized by phase scope
the field does not introduce nondeterministic metadata into canonical identity
the effect on replay and persistence semantics is explicitly documented

No derived field may become authoritative through implementation convenience.

6. Transition Pipeline

Phase 3 freezes the deterministic transition pipeline in the following order:

request validation
contract conformance verification
state transition apply
revision increment
budget updates
evidence append
state packet generation

This order is authoritative. Any implementation that changes the order changes system semantics and is invalid.

7. Ledger and Replay

The ledger records successful transitions as typed execution history. It is not a parallel state system. It is subordinate to the harness and exists to preserve reconstructable history.

Phase 4 introduces a typed, append-only in-memory ledger. Typed ledger entries store only typed snapshots. They do not store JSON strings, byte blobs, encoded mirrors, or serialized payloads.

If ledger append fails, the transition must be treated as failed and canonical state must not advance. Partial transitions are not authorized.

Replay is reconstructive only. Replay reads typed ledger entries and reconstructs state mechanically. Replay must not re-run transition logic, validation logic, planner logic, or deserialization logic.

Replay begins from the canonical genesis state defined by the harness schema. Genesis state must be deterministic and phase-stable.

Replay correctness must depend only on typed ledger entries. Any serialized form introduced later is non-authoritative and cannot become a prerequisite for replay correctness.

8. Verification Boundary

Verification is external to planning. A planner may request verification, but it may not declare success by assertion.

Verifier components are authoritative only within their declared scope. For example:

parse validators report syntax validity only
lint validators report configured lint findings only
compile validators report build success or failure only
test validators report deterministic test outcomes only
schema validators report contract shape violations only
policy validators report allowed or rejected operations only

No verifier may infer semantic correctness outside its declared capability.

9. Phase Discipline

AJENTIC advances through explicit phases. Each phase introduces only the smallest mechanism necessary to preserve the control model while adding a new capability.

Phase progression must remain contract-first and phase-gated. Future-phase infrastructure must not be introduced early under convenience justifications.

10. Architectural Invariants

The following invariants are always in force:

typed canonical state is the only authoritative representation
contracts remain authoritative
the harness owns canonical state
planner-visible reality is bounded and reduced
tool use is protocol-bound
editing is transactional
verification is external to planning
execution remains deterministic unless explicitly re-scoped
replay remains reconstructive
serialized and normalized forms are non-authoritative unless a later phase explicitly defines otherwise
behavior remains phase-scoped
10.1 Global Determinism Rule

All governed system surfaces must behave deterministically within their declared scope.

This requirement applies to:

execution transitions
tools
validators
normalization routines
state packet generation
failure reduction

If a surface cannot be made deterministic, it must be explicitly declared nondeterministic and isolated from replay identity.

The following invariants are always in force:

contracts remain authoritative
the harness owns canonical state
planner-visible reality is bounded and reduced
tool use is protocol-bound
editing is transactional
verification is external to planning
execution remains deterministic unless explicitly re-scoped
replay remains reconstructive
serialized forms are non-authoritative unless a later phase explicitly defines otherwise
behavior remains phase-scoped
11. Repository Interpretation Rule

If implementation behavior and the authoritative documents disagree, the implementation is wrong.
