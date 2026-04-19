# NORMALIZATION SPEC

## Normalization Spec
1. Purpose

Normalization defines the canonical representation rules required for deterministic comparison, stable digests, and replay identity in later phases.

Replay Independence Rule

Normalization must not affect replay correctness.

Replay correctness is defined solely by typed ledger entries and canonical genesis state. Normalized, serialized, or digested representations must not become prerequisites for replay reconstruction.

Normalization Versioning Rule

Normalization rules must be versioned. Any change to normalization logic must increment the normalization rule version so that cross-run comparison and digest stability remain auditable.

Normalization Scope Expansion Rule

New normalized surfaces may be introduced only when:

the surface is explicitly authorized by phase scope
backward compatibility behavior is defined
replay independence is preserved

Normalization is a cross-run identity concern. It is not part of Phase 4 typed replay correctness.

2. Scope Boundary

Normalization does not define canonical harness state. It defines canonical derived representations used where stable comparison or digesting is required.

Typed ledger entries remain authoritative for replay correctness.

3. Canonical Rules

When normalization is introduced for an authorized surface, it should govern:

UTF-8 encoding
LF line endings
stable JSON key ordering
stable diff formatting
stable search result ordering
stable reduced failure packet structure
4. Phase Boundary Rule

Normalization must not be introduced into earlier phases in ways that create a second authoritative state representation.

Replay correctness must not depend on normalization.

5. Authority Rule

Normalized forms are derivative unless a later phase explicitly defines a normalized representation as authoritative for a specific bounded surface.
