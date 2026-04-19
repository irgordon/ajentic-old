# VALIDATOR BOUNDARY MAP

## Validator Boundary Map
1. Purpose

The validator boundary map defines the scope, authority, and limits of each verification surface. Validators are authoritative only within declared capability.

2. General Boundary Rule

Validators may report mechanical outcomes within their scope. Validators may not infer semantic correctness beyond that scope.

3. Parse Validator

Scope:

syntax validity for supported formats

May:

report parse success or failure
identify file and location of syntax failures

May not:

infer style quality
infer runtime behavior
infer design quality
4. Lint Validator

Scope:

configured lint rules

May:

report lint violations
report rule IDs and locations

May not:

declare functional correctness
infer business-rule compliance
5. Compile Validator

Scope:

build success or failure in configured target scope

May:

report compiler diagnostics
identify blocked code paths due to compile failure

May not:

declare runtime correctness
infer behavioral correctness from successful compilation
6. Test Validator

Scope:

deterministic execution of authorized tests

May:

report pass/fail results
report primary failure sites
associate a failure with the executed test target

May not:

infer unrelated system correctness
classify unrelated failures as relevant without explicit mapping rules
7. Schema Validator

Scope:

contract shape and schema conformance

May:

report missing fields
report invalid field types
report shape violations

May not:

infer planner intent outside schema semantics
8. Policy Validator

Scope:

repository and harness rule enforcement

May:

allow or reject operations
report violated policy rules

May not:

redefine contract semantics
infer correctness of a mechanically invalid action
9. Failure Reduction Rule

Raw validator output must be reduced before planner exposure. Reduced failure packets should identify:

primary signal
relevant file or test location
bounded context
suspected code sites when justified

Secondary cascading failures should be suppressed or marked dependent where possible.
