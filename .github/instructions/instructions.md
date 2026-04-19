# AJENTIC Repository Instructions

AJENTIC is developed in a contract-first, phase-gated, drift-resistant manner.

This file defines repository-wide operating rules for controlled development.
These rules remain authoritative unless an explicit phase prompt states otherwise.

## Current Development Posture

The repository is in controlled, phase-governed development.

Priority order is:

1. phase correctness
2. boundary preservation
3. deterministic behavior
4. contract integrity
5. implementation progress

If implementation progress conflicts with phase correctness or boundary preservation, implementation progress loses.

## Core Rule

Do only the work explicitly required or explicitly authorized by the current phase prompt.

If a file, structure, behavior, dependency, or implementation detail is not explicitly authorized in the current phase, do not create, infer, expand, or “helpfully” add it.

Absence is intentional unless explicitly overridden.

## Phase Objective Model

Early phases establish structure.

Later phases introduce controlled behavior.

All phases preserve contract authority.

Phases progress in this general sequence:

- structural definition
- contract mirroring
- controlled execution
- validation and enforcement
- system refinement

Do not skip phases.

Do not merge phases.

Do not anticipate later-phase work.

## Phase Authorization Rule

Behavior may be implemented only when explicitly authorized by the current phase.

When behavior is authorized:

- behavior must operate on existing contract types
- behavior must remain within declared execution modules
- behavior must not redefine contract structure
- behavior must remain phase-scoped
- behavior must remain deterministic unless explicitly authorized otherwise

Contract structure remains authoritative over behavior at all times.

## Allowed Work

Only the following kinds of work are allowed when explicitly requested by a phase prompt:

- creating explicitly named files and directories
- adding placeholder content
- creating valid workspace manifests
- creating valid crate manifests
- creating parseable Rust module scaffolding
- creating contract type mirrors
- implementing explicitly authorized execution behavior
- adding narrowly scoped CI scaffolding required by the phase
- adding validation logic explicitly required by the phase

## Prohibited Work

Do not:

- invent files not explicitly requested
- invent architecture not explicitly defined
- implement behavior not authorized by the current phase
- redefine contract structure without explicit instruction
- widen schemas beyond current phase
- introduce hidden state transitions
- introduce retry behavior unless explicitly authorized
- introduce scheduling behavior unless explicitly authorized
- introduce normalization behavior unless explicitly authorized
- introduce subprocess behavior unless explicitly authorized
- introduce convenience utilities or helper modules unless explicitly required
- add third-party dependencies unless explicitly required
- replace placeholders with speculative implementations
- merge phases together
- create future-phase surfaces early

## Rust Execution Rule

Rust code must remain phase-consistent.

During structural phases:

- modules may exist only to preserve declared structure
- contract types may exist only to mirror approved schemas
- no execution logic may be introduced

During execution phases:

- execution logic must exist only inside explicitly declared execution modules
- contract modules must remain structure-only
- state mutation must occur only through defined execution paths
- contract types must not contain behavior

## Module Wiring Rule

Do not modify parent module wiring or crate exposure unless explicitly requested by the current phase prompt.

Only declare modules inside the phase-authorized module surface.

## Contract Authority Rule

Contracts define system shape.

Behavior must conform to contract structure.

Behavior must not redefine contract structure.

Behavior must not introduce new contract semantics without explicit authorization.

## Determinism Rule

All repository behavior must be deterministic unless explicitly authorized otherwise.

Deterministic behavior means:

- identical inputs produce identical outputs
- execution order is predictable
- state transitions are explicit
- outputs are reproducible

Execution must not:

- rely on randomness
- rely on system time unless explicitly authorized
- perform hidden retries
- perform implicit background work
- produce nondeterministic ordering

## Schema Rule

Schema files must remain exactly as required by the current phase.

Populate schema structure only when explicitly authorized.

Do not infer schema structure.

Do not expand schema semantics ahead of phase.

Schema changes must remain structural unless explicitly authorized.

## Policy Rule

Policy files define configuration surfaces.

Policy semantics may be introduced only when explicitly authorized by the phase.

Do not infer:

- enforcement logic
- runtime behavior
- escalation behavior
- validation rules
- policy decision logic

unless explicitly requested.

## Documentation Rule

Documentation defines boundaries.

Documentation does not define behavior unless explicitly required.

Do not expand placeholder documentation into specification-level detail unless explicitly authorized.

Do not infer design decisions from naming alone.

## Workflow Rule

Workflow files define automation boundaries.

Workflows may begin as placeholders.

Active enforcement logic must be introduced only when explicitly authorized by the phase.

Do not silently convert placeholder workflows into enforcement systems.

## Tracking Rule

Git does not track empty directories.

If a required directory would otherwise be empty, create the smallest possible placeholder file needed to preserve it in version control.

Do not place implementation content into tracking placeholders.

## Minimality Rule

Prefer the smallest valid change that satisfies the explicit phase requirement.

When deciding between:

- a narrower valid change
- a broader “more complete” change

choose the narrower valid change.

## Ambiguity Rule

When the phase prompt is ambiguous, interpret ambiguity conservatively.

Do not resolve ambiguity by adding more structure.

Resolve ambiguity by doing less.

## Stop Rule

Stop immediately when the explicit completion criteria for the phase are met.

Do not continue with:

- cleanup beyond requested scope
- extra scaffolding
- speculative follow-on work
- future-phase preparation not explicitly required

## Authority Order

When rules appear to conflict, use this order:

1. explicit current phase prompt
2. this file
3. AGENT.md
4. other repository documentation
5. general convention
6. helpfulness

General convention is never authority by itself.

## Intended Outcome

The repository advances in narrow, auditable, phase-safe increments.

Overbuilding is failure.  
Speculative completeness is failure.  
Phase drift is failure.
