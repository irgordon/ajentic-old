use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerifierResult {
    pub verifier_id: String,
    pub verifier_class: VerifierClass,
    pub status: VerifierStatus,
    pub scope: Scope,
    pub summary: String,
    pub findings: Findings,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum VerifierClass {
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
pub enum VerifierStatus {
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
    #[serde(rename = "error")]
    Error,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scope {
    pub path: String,
    pub lines: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Findings {
    pub items: Vec<FindingItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FindingItem {
    pub id: String,
    pub message: String,
}
