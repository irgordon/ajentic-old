# HARNESS SCHEMA

## Harness State Schema
1. Purpose

The harness state schema defines the canonical system state independent of planner context. It is the authoritative representation of task progress.

2. Core Fields

A conformant harness state includes logical fields for:

task_id
state_revision
goal
status
planner_tier
current_focus
hypotheses
evidence
recent_actions
budgets
verification_status
3. Ownership

Only the harness may mutate canonical state. The planner may propose actions that cause the harness to mutate state if the request is accepted.

4. Revision Rule

Every accepted action increments state_revision exactly once. Rejected actions do not advance revision.

5. Focus Window

The harness defines the current visible working window. This window constrains what the planner may inspect or edit by default.

6. Hypotheses

Hypotheses are bounded planner-facing working assumptions maintained in canonical state. They are not proof. They may be active, supported, contradicted, or retired according to later policy and verifier outcomes.

7. Evidence

Evidence records task-relevant observations in bounded form. Evidence must remain decision-grade rather than exhaustive. Evidence accumulation is deterministic and phase-scoped.

8. Budgets

Budgets constrain planner-visible and planner-actionable operations. Representative budget categories include:

remaining_edit_attempts
remaining_verify_attempts
remaining_escalations
max_visible_lines
max_search_results
9. Verification Status

Verification status records the current known state of parse, lint, compile, tests, and other later validator outcomes.

10. Determinism Rule

Canonical state must be sufficient for deterministic execution when interpreted together with authoritative contracts, policy, and governed execution rules.
