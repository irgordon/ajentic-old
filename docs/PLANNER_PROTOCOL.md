# PLANNER PROTOCOL

## Planner Protocol
### 1. Purpose

The planner protocol defines the only valid interface through which a planner may request work from AJENTIC. Planner behavior is not authoritative. Only protocol-conformant requests are admissible.

### 2. Request Model

Each planner step produces exactly one request object. Multi-action bundling is forbidden.

A planner request includes the following logical fields:

task_id
state_revision
planner_id
intent
rationale_summary
expected_outcome
tool_call
fallback
3. Request Semantics
3.1 task_id

Identifies the logical task under execution. It must match the active task in canonical state.

#### 3.2 state_revision

Must equal the current harness state revision. Requests carrying stale revisions must be rejected.

#### 3.3 planner_id

Identifies the proposing planner instance or tier.

#### 3.4 intent

Declares the top-level operation class.

Allowed intents are closed and versioned:

search
read
edit
verify
summarize
escalate
stop

No other intent is valid without protocol version change.

#### 3.5 rationale_summary

Provides a bounded explanation for why the action is being requested.

#### 3.6 expected_outcome

States what the planner expects to learn or change if the request succeeds.

#### 3.7 tool_call

Contains the requested operation name and arguments. Exactly one tool call is allowed per request.

#### 3.8 fallback

Provides a bounded alternate path if the requested action fails or yields no useful result.

### 4. Protocol Rules

The planner:

may request only one tool call per step
may not mutate canonical state directly
may not bypass state revision checks
may not request unrestricted repository access unless policy explicitly authorizes it
may not declare success without verifier or harness evidence
### 5. Tool Surface

The default tool surface is minimal and purpose-built.

#### 5.1 Read/Search Tools
find_file
search_file
search_dir
open_file
scroll_file
show_diff
5.2 Mutation Tools
edit_range
5.3 Verification Tools
run_parse
run_lint
run_compile
run_schema_validation
run_tests
read_failure_summary
5.4 State Tools
get_state_packet
summarize_context
### 6. Disallowed Defaults

The planner may not receive by default:

raw shell access
arbitrary command execution
full repository dumps
unrestricted recursive file reads
arbitrary network access
full environment variable dumps

These are extension surfaces and require explicit policy.

### 7. Harness Responses

For each accepted request, the harness returns a structured planner response that includes:

acceptance status
state revision outcome
tool outcome
reduced evidence packet
policy warnings or rejections
next-step admissibility metadata
### 8. Planner Tier Equality

Different planner tiers may differ in capability, but they must satisfy the same request protocol. Higher capability does not imply broader default authority.
