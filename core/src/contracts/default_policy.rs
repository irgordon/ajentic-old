use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefaultPolicy {
    pub protocol_version: String,
    pub visibility_limits: VisibilityLimits,
    pub search_limits: SearchLimits,
    pub edit_limits: EditLimits,
    pub post_edit_requirements: PostEditRequirements,
    pub escalation: Escalation,
    pub planner_class_permissions: PlannerClassPermissions,
    pub verifier_class_permissions: VerifierClassPermissions,
    pub allowed_operations: Vec<Operation>,
    pub denied_operations: Vec<Operation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VisibilityLimits {
    pub max_visible_lines: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SearchLimits {
    pub max_search_results: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EditLimits {
    pub max_edit_lines: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PostEditRequirements {
    pub require_parse_after_edit: bool,
    pub require_lint_after_edit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Escalation {
    pub allow_hosted_escalation: bool,
    pub max_escalations_per_task: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerClassPermissions {
    pub local_default: PlannerClassPermission,
    pub hosted_escalation: PlannerClassPermission,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerClassPermission {
    pub enabled: bool,
    pub allowed_operations: Vec<Operation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerifierClassPermissions {
    pub parse: VerifierClassPermission,
    pub lint: VerifierClassPermission,
    pub compile: VerifierClassPermission,
    pub schema: VerifierClassPermission,
    pub policy: VerifierClassPermission,
    pub tests: VerifierClassPermission,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerifierClassPermission {
    pub enabled: bool,
    pub allowed_operations: Vec<Operation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Operation {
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
