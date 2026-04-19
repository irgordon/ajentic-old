# STATE PACKET SPEC

## State Packet Spec
1. Purpose

The state packet is the bounded planner-visible projection of canonical state. It exists to maximize task-relevant information density while preserving the governance boundary.

2. Required Components

A state packet should include, at minimum:

task summary
active hypotheses
decision-grade evidence
current file window
recent diff summary
current budgets
primary failure summaries
recent action summary
3. Prohibited Defaults

A state packet must not include by default:

entire repository trees
full logs
raw multi-thousand-line test output
entire file contents beyond the visibility budget
unbounded search result lists
unrestricted diffs
4. Design Rule

The packet should expose enough information for the planner to propose the next bounded action without granting unrestricted context.

5. Reduction Rule

State packets are reduced projections, not raw state dumps. The harness is responsible for reduction, filtering, and bounded presentation.
