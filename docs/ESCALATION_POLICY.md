# ESCALATION POLICY

## Escalation Policy
1. Purpose

Escalation policy defines when a higher planner tier may be invoked and what information it may receive.

2. Default Rule

The default planner tier should remain the baseline operating planner for reproducibility, bounded perception, and phase-safe execution.

3. Escalation Triggers

Escalation may be authorized for bounded hard cases such as:

repeated failed repair loops
conflicting evidence across candidate sites
near-exhausted budgets at task-critical points
persistent low-confidence hypothesis quality
explicit policy-defined hard cases
4. Escalation Limits

Escalation is budgeted and policy-controlled. It is not a free fallback path.

5. Escalation Packet Rule

An escalated planner receives only a curated state packet. It does not receive unrestricted repository or environment exposure.

6. Equal Contract Rule

Escalated planners operate under the same protocol as the default planner. Stronger models do not receive broader default authority.
