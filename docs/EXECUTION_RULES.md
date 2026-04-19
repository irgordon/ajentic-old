# EXECUTION RULES

## Execution Rules
1. Purpose

Execution rules define how accepted planner requests are converted into governed system behavior.

2. General Rule

Planning is advisory. Execution is governed. The harness decides whether a request is admissible, how it is interpreted, and what state mutation follows.

3. Deterministic Transition Order

The transition pipeline executes in this order:

request validation
contract conformance verification
state transition apply
revision increment
budget updates
evidence append
state packet generation

This order is frozen for Phase 3 and must not change without an explicit phase-authorized redesign.

3.1 Atomicity Rule

All transitions are atomic. If any step fails, no part of the transition may commit.

Canonical state revision, evidence append, and ledger append must succeed together. If any required step fails, the system must return failure and canonical state must remain unchanged.

3.2 Tool Determinism and Version Stability

All tools invoked by the executor must produce deterministic results for identical inputs within the same versioned environment.

Tool versions must be pinned or otherwise explicitly declared as part of the governed execution environment. Replay identity must depend on stable tool versions.

The transition pipeline executes in this order:

request validation
contract conformance verification
state transition apply
revision increment
budget updates
evidence append
state packet generation

This order is frozen for Phase 3 and must not change without an explicit phase-authorized redesign.

4. Request Validation

The harness validates request shape, revision alignment, intent legality, tool-call structure, and policy admissibility before transition.

5. Transactional Editing

Edits are transactional. An edit request must specify:

path
start line
end line
expected original content
replacement content

The harness must validate target range, expected content match, edit size limits, and write authorization before mutation. Required post-edit gates must run before commit. If validation fails, the original file remains unchanged.

6. Search and Read Rules

Search and read operations are bounded.

search results must be capped
file reads must be windowed
line numbers must be explicit
overly broad output should be refused and refinement requested
7. State Packet Generation

The planner receives a reduced state packet rather than raw canonical state by default. The packet must maximize decision-grade information density rather than raw information volume.

8. Failure Rule

If any governed execution step fails, the harness returns structured failure information without mutating canonical state beyond the boundary authorized for that failure condition.
