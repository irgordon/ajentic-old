# SERIALIZATION_RULES.md

## 1. Purpose

This document defines the authoritative serialization rules for AJENTIC Phase 5.

Serialization exists only to encode and decode typed ledger entries without changing their meaning, identity, or replay result. Serialization is derivative and non-authoritative.

## 2. Scope

This document governs only the rules required for deterministic and reversible serialization of typed ledger entries.

This document defines:

- deterministic encoding requirements
- deterministic decoding requirements
- reversibility requirements
- nondeterminism prohibitions
- versioning requirements
- non-authoritative status of serialized forms

This document does not define:

- syntax details
- file formats
- transport formats
- implementation details
- library selection details beyond later phase authorization

## 3. Serialization Authority Rule

Serialized data is non-authoritative.

Typed ledger entries remain authoritative execution history.
Typed canonical state remains the only authoritative system state.
Replay correctness must not depend on serialized form.

Serialized representations may mirror typed entries, but they must not define canonical identity or replay truth.

## 4. Deterministic Encoding Invariant

Encoding must be deterministic.

For identical typed input under the same authorized serialization version, encoding must produce the same serialized result.

Encoding must not vary based on:

- runtime environment
- process state
- host-specific metadata
- timestamps
- random values
- implicit ordering drift
- nondeterministic library behavior within the authorized environment

Deterministic encoding is required because serialization must preserve cross-run identity rather than create a second representation of truth.

## 5. Deterministic Decoding Invariant

Decoding must be deterministic.

For identical serialized input under the same authorized serialization version, decoding must produce the same typed ledger entry result.

Decoding must not:

- infer missing values
- synthesize missing fields
- reinterpret ambiguous content heuristically
- repair invalid serialized data silently
- normalize values during reconstruction
- alter authoritative typed meaning

## 6. Round-Trip Reversibility Invariant

The following invariant is binding:

`decode(encode(entry)) == entry`

This invariant must hold for every authoritative typed ledger entry accepted by the system under the same authorized serialization version.

Serialization is correct only if typed entry equality is preserved exactly across round-trip transformation.

## 7. Prohibition on Nondeterministic Metadata

Serialization must not introduce nondeterministic metadata into replay-relevant content.

Prohibited nondeterministic metadata includes, but is not limited to:

- timestamps
- random identifiers
- host-local ordering artifacts
- process-local state
- environment-derived values
- opaque runtime-generated fields

If metadata is ever introduced in later phases for non-authoritative use, it must remain explicitly outside replay correctness and canonical identity.

## 8. Prohibition on Authoritative Serialized State

Serialized state must not become authoritative.

Serialized representations must not:

- redefine ledger identity
- redefine canonical state identity
- serve as replay truth
- override typed ledger entries
- serve as the authoritative source of state meaning
- become required as a correctness precondition for replay

Replay correctness is defined over typed ledger entries only.

## 9. Failure Semantics

Serialization and decoding failure must be explicit.

Failure must not:

- expose partial authoritative state
- cause inferred value substitution
- repair invalid content silently
- weaken typed equality requirements
- convert malformed data into accepted authoritative data

If serialization or decoding fails, failure must be returned without reinterpretation.

## 10. Versioning Rule

Serialization rules must be versioned.

Any change that alters serialized structure, decoding behavior, or round-trip interpretation must increment the serialization version.

Version changes must not silently alter the meaning of existing authoritative typed entries.

A new serialization version may be introduced in later phases only if:

- the change is explicit
- version identity is stable
- replay authority remains typed-only
- backward-compatibility behavior is explicitly defined

## 11. Stability Rule

Future phases must not weaken these serialization rules.

In particular, future phases must not:

- make serialized form authoritative
- allow nondeterministic encoding
- allow nondeterministic decoding
- weaken round-trip equality
- reinterpret invalid data heuristically

## 12. Phase 5 Serialization Invariant Summary

The following rules are binding:

- serialized data is non-authoritative
- encoding must be deterministic
- decoding must be deterministic
- round-trip reversibility must hold exactly
- nondeterministic metadata is prohibited
- replay correctness must not depend on serialized form
- serialization changes must be versioned explicitly
