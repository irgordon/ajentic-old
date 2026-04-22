pub const EXECUTION_TRANSFER_VERSION: &str = "phase7.transfer.v1";
pub const EXECUTION_ENVIRONMENT_VERSION: &str = "ajentic-phase7-env-v1";

#[derive(Debug, Clone)]
pub struct ExecutionState {
    pub state_revision: i64,
}

#[derive(Debug, Clone)]
pub struct ExecutionTransferResult {
    pub transfer_version: &'static str,
    pub environment_version: &'static str,
    pub pre_transfer_state: ExecutionState,
    pub post_transfer_state: ExecutionState,
}

#[derive(Debug, Clone)]
pub struct ExecutionTransferSequence {
    pub transfer_version: &'static str,
    pub environment_version: &'static str,
    pub transfers: Vec<ExecutionTransferResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferError {
    MalformedExecutionState,
}

pub fn transfer_execution(
    current: &ExecutionState,
) -> Result<ExecutionTransferResult, TransferError> {
    if current.state_revision < 0 {
        return Err(TransferError::MalformedExecutionState);
    }

    Ok(ExecutionTransferResult {
        transfer_version: EXECUTION_TRANSFER_VERSION,
        environment_version: EXECUTION_ENVIRONMENT_VERSION,
        pre_transfer_state: current.clone(),
        post_transfer_state: current.clone(),
    })
}

pub fn transfer_sequence(
    states: &[ExecutionState],
) -> Result<ExecutionTransferSequence, TransferError> {
    let mut transfers = Vec::with_capacity(states.len());

    for state in states {
        transfers.push(transfer_execution(state)?);
    }

    Ok(ExecutionTransferSequence {
        transfer_version: EXECUTION_TRANSFER_VERSION,
        environment_version: EXECUTION_ENVIRONMENT_VERSION,
        transfers,
    })
}
