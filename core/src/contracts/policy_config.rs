use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfig {
    pub protocol_version: String,
    pub visibility_limits: PolicyConfigVisibilityLimits,
    pub search_limits: PolicyConfigSearchLimits,
    pub edit_limits: PolicyConfigEditLimits,
    pub post_edit_requirements: PolicyConfigPostEditRequirements,
    pub escalation: PolicyConfigEscalation,
    pub planner_class_permissions: PolicyConfigPlannerClassPermissions,
    pub verifier_class_permissions: PolicyConfigVerifierClassPermissions,
    pub allowed_operations: Vec<PolicyConfigAllowedOperation>,
    pub denied_operations: Vec<PolicyConfigDeniedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigVisibilityLimits {
    pub max_visible_lines: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigSearchLimits {
    pub max_search_results: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigEditLimits {
    pub max_edit_lines: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigPostEditRequirements {
    pub require_parse_after_edit: bool,
    pub require_lint_after_edit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigEscalation {
    pub allow_hosted_escalation: bool,
    pub max_escalations_per_task: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigPlannerClassPermissions {
    pub local_default: PolicyConfigPlannerClassPermissionsLocalDefault,
    pub hosted_escalation: PolicyConfigPlannerClassPermissionsHostedEscalation,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigPlannerClassPermissionsLocalDefault {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigPlannerClassPermissionsLocalDefaultAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigPlannerClassPermissionsLocalDefaultAllowedOperation {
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
pub struct PolicyConfigPlannerClassPermissionsHostedEscalation {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigPlannerClassPermissionsHostedEscalationAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigPlannerClassPermissionsHostedEscalationAllowedOperation {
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
pub struct PolicyConfigVerifierClassPermissions {
    pub parse: PolicyConfigVerifierClassPermissionsParse,
    pub lint: PolicyConfigVerifierClassPermissionsLint,
    pub compile: PolicyConfigVerifierClassPermissionsCompile,
    pub schema: PolicyConfigVerifierClassPermissionsSchema,
    pub policy: PolicyConfigVerifierClassPermissionsPolicy,
    pub tests: PolicyConfigVerifierClassPermissionsTests,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyConfigVerifierClassPermissionsParse {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigVerifierClassPermissionsParseAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigVerifierClassPermissionsParseAllowedOperation {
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
pub struct PolicyConfigVerifierClassPermissionsLint {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigVerifierClassPermissionsLintAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigVerifierClassPermissionsLintAllowedOperation {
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
pub struct PolicyConfigVerifierClassPermissionsCompile {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigVerifierClassPermissionsCompileAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigVerifierClassPermissionsCompileAllowedOperation {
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
pub struct PolicyConfigVerifierClassPermissionsSchema {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigVerifierClassPermissionsSchemaAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigVerifierClassPermissionsSchemaAllowedOperation {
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
pub struct PolicyConfigVerifierClassPermissionsPolicy {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigVerifierClassPermissionsPolicyAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigVerifierClassPermissionsPolicyAllowedOperation {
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
pub struct PolicyConfigVerifierClassPermissionsTests {
    pub enabled: bool,
    pub allowed_operations: Vec<PolicyConfigVerifierClassPermissionsTestsAllowedOperation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PolicyConfigVerifierClassPermissionsTestsAllowedOperation {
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
pub enum PolicyConfigAllowedOperation {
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
pub enum PolicyConfigDeniedOperation {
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
