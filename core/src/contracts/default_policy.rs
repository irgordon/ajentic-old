use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicy {
    pub protocol_version: String,
    pub visibility_limits: DefaultPolicyVisibilityLimits,
    pub search_limits: DefaultPolicySearchLimits,
    pub edit_limits: DefaultPolicyEditLimits,
    pub post_edit_requirements: DefaultPolicyPostEditRequirements,
    pub escalation: DefaultPolicyEscalation,
    pub planner_class_permissions: DefaultPolicyPlannerClassPermissions,
    pub verifier_class_permissions: DefaultPolicyVerifierClassPermissions,
    pub allowed_operations: Vec<DefaultPolicyAllowedOperation>,
    pub denied_operations: Vec<DefaultPolicyDeniedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVisibilityLimits {
    pub max_visible_lines: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicySearchLimits {
    pub max_search_results: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyEditLimits {
    pub max_edit_lines: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyPostEditRequirements {
    pub require_parse_after_edit: bool,
    pub require_lint_after_edit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyEscalation {
    pub allow_hosted_escalation: bool,
    pub max_escalations_per_task: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyPlannerClassPermissions {
    pub local_default: DefaultPolicyPlannerClassPermissionsLocalDefault,
    pub hosted_escalation: DefaultPolicyPlannerClassPermissionsHostedEscalation,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyPlannerClassPermissionsLocalDefault {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyPlannerClassPermissionsLocalDefaultAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyPlannerClassPermissionsLocalDefaultAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyPlannerClassPermissionsHostedEscalation {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyPlannerClassPermissionsHostedEscalationAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyPlannerClassPermissionsHostedEscalationAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVerifierClassPermissions {
    pub parse: DefaultPolicyVerifierClassPermissionsParse,
    pub lint: DefaultPolicyVerifierClassPermissionsLint,
    pub compile: DefaultPolicyVerifierClassPermissionsCompile,
    pub schema: DefaultPolicyVerifierClassPermissionsSchema,
    pub policy: DefaultPolicyVerifierClassPermissionsPolicy,
    pub tests: DefaultPolicyVerifierClassPermissionsTests,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVerifierClassPermissionsParse {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyVerifierClassPermissionsParseAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyVerifierClassPermissionsParseAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVerifierClassPermissionsLint {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyVerifierClassPermissionsLintAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyVerifierClassPermissionsLintAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVerifierClassPermissionsCompile {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyVerifierClassPermissionsCompileAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyVerifierClassPermissionsCompileAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVerifierClassPermissionsSchema {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyVerifierClassPermissionsSchemaAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyVerifierClassPermissionsSchemaAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVerifierClassPermissionsPolicy {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyVerifierClassPermissionsPolicyAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyVerifierClassPermissionsPolicyAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicyVerifierClassPermissionsTests {
    pub enabled: bool,
    pub allowed_operations: Vec<DefaultPolicyVerifierClassPermissionsTestsAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyVerifierClassPermissionsTestsAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyAllowedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DefaultPolicyDeniedOperation {
    #[serde(rename = "find_file")]
    FindFile,
    #[serde(rename = "search_file")]
    SearchFile,
    #[serde(rename = "search_dir")]
    SearchDir,
    #[serde(rename = "open_file")]
    OpenFile,
    #[serde(rename = "scroll_file")]
    ScrollFile,
    #[serde(rename = "show_diff")]
    ShowDiff,
    #[serde(rename = "edit_range")]
    EditRange,
    #[serde(rename = "run_parse")]
    RunParse,
    #[serde(rename = "run_lint")]
    RunLint,
    #[serde(rename = "run_compile")]
    RunCompile,
    #[serde(rename = "run_schema_validation")]
    RunSchemaValidation,
    #[serde(rename = "run_tests")]
    RunTests,
    #[serde(rename = "read_failure_summary")]
    ReadFailureSummary,
    #[serde(rename = "get_state_packet")]
    GetStatePacket,
    #[serde(rename = "summarize_context")]
    SummarizeContext,
}
