# AJENTIC Repository Instructions

AJENTIC is developed in a contract-first, phase-gated, drift-resistant manner.

This file defines repository-wide operating rules for early development.
During Phases 0 through 2, these rules are authoritative unless an explicit phase prompt states otherwise.

## Current Development Posture

The repository is in early controlled build-out.

Priority order is:

1. phase correctness
2. boundary preservation
3. deterministic structure
4. parseable scaffolding
5. implementation progress

If implementation progress conflicts with phase correctness or boundary preservation, implementation progress loses.

## Core Rule

Do only the work explicitly required by the current phase prompt.

If a file, structure, behavior, dependency, or implementation detail is not explicitly required in the current phase, do not create, infer, expand, or “helpfully” add it.

Absence is intentional unless explicitly overridden.

## Early-Phase Objective

Phases 0 through 2 exist to establish:

- repository structure
- protocol/document/schema surfaces
- crate/module boundaries
- policy surfaces
- test and workflow scaffolding
- deterministic execution constraints

These phases do not authorize broad implementation.

## Allowed Work in Early Phases

Only the following kinds of work are allowed when explicitly requested by phase prompt:

- creating explicitly named files and directories
- adding placeholder content
- creating valid workspace manifests
- creating valid placeholder crate manifests
- creating parseable Rust module scaffolding
- creating placeholder schema files
- creating placeholder policy files
- creating placeholder documentation headings
- creating tracked placeholder files for otherwise-empty directories
- adding narrowly scoped CI scaffolding required by the phase

## Prohibited Work in Early Phases

Do not:

- invent files not explicitly requested
- invent architecture not explicitly defined
- implement AJENTIC runtime behavior
- define protocol semantics ahead of phase
- define policy semantics ahead of phase
- widen schemas beyond current phase
- add planner logic
- add verifier logic
- add replay logic
- add normalization rules beyond placeholder form
- add subprocess behavior beyond placeholder form
- add convenience utilities, helper modules, wrappers, or adapters unless explicitly required
- add third-party dependencies unless explicitly required
- replace placeholders with “starter implementations”
- merge phases together
- create future-phase surfaces early

## Rust-Specific Rule

During placeholder and scaffolding phases:

- `lib.rs` may declare modules only when explicitly required
- placeholder modules may exist only to preserve declared structure
- no structs, enums, traits, impl blocks, functions, constants, or logic may be added unless explicitly required by current phase
- manifests must remain minimal and phase-justified

## Schema Rule

Schema files must remain exactly as required by the current phase.

If the phase requires placeholder schema files, do not populate them beyond the allowed placeholder content.

Do not add:
- `$schema`
- `title`
- `type`
- `properties`
- validation keywords
- inferred schema structure

unless explicitly required by the current phase.

## Policy Rule

Policy files must remain placeholder-only unless the current phase explicitly authorizes policy semantics.

Do not infer:
- ceilings
- budgets
- allowed tools
- rejection semantics
- escalation rules
- verification requirements

unless explicitly requested.

## Documentation Rule

Early documentation is boundary-setting documentation.

Do not expand placeholder docs into full specifications unless the phase explicitly calls for it.

Do not infer missing design decisions from naming alone.

## Workflow Rule

Workflow files may be created early as syntactically valid placeholders.
Do not add substantive enforcement logic until the phase explicitly requires it.

Do not silently convert placeholder workflows into active governance workflows.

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
3. other repository instructions and docs
4. general convention
5. helpfulness

General convention is never authority by itself.

## Intended Outcome

The repository should advance in narrow, auditable, phase-safe increments.

Overbuilding is failure.
Speculative completeness is failure.
Phase drift is failure.
