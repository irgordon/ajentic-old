pub const EXECUTION_TRANSFER_VERSION: &str = "phase7.transfer.v1";
pub const EXECUTION_ENVIRONMENT_VERSION: &str = "ajentic-phase7-env-v1";

#[derive(Debug, Clone)]
pub struct ExecutionState {
    pub state_revision: i64,
}

#[derive(Debug, Clone)]
pub struct ExecutionTransfer {
    pub transfer_version: &'static str,
    pub environment_version: &'static str,
    pub pre_transfer_state: ExecutionState,
    pub post_transfer_state: ExecutionState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionTransferError {
    MalformedExecutionState,
}

pub fn transfer_execution(
    current: &ExecutionState,
) -> Result<ExecutionTransfer, ExecutionTransferError> {
    if current.state_revision < 0 {
        return Err(ExecutionTransferError::MalformedExecutionState);
    }

    Ok(ExecutionTransfer {
        transfer_version: EXECUTION_TRANSFER_VERSION,
        environment_version: EXECUTION_ENVIRONMENT_VERSION,
        pre_transfer_state: current.clone(),
        post_transfer_state: current.clone(),
    })
}
