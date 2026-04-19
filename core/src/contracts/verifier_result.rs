use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerifierResult {
    pub verifier_id: String,
    pub verifier_class: VerifierResultVerifierClass,
    pub status: VerifierResultStatus,
    pub scope: VerifierResultScope,
    pub summary: String,
    pub findings: VerifierResultFindings,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum VerifierResultVerifierClass {
    #[serde(rename = "parse")]
    Parse,
    #[serde(rename = "lint")]
    Lint,
    #[serde(rename = "compile")]
    Compile,
    #[serde(rename = "schema")]
    Schema,
    #[serde(rename = "policy")]
    Policy,
    #[serde(rename = "tests")]
    Tests,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum VerifierResultStatus {
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
    #[serde(rename = "error")]
    Error,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerifierResultScope {
    pub path: String,
    pub lines: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerifierResultFindings {
    pub items: Vec<VerifierResultFindingsItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerifierResultFindingsItem {
    pub id: String,
    pub message: String,
}
