pub mod budget;
pub mod evidence;
pub mod executor;
pub mod state_machine;
pub mod transitions;
pub mod validator;

pub type HarnessResult<T> = Result<T, String>;

pub use transitions::execute_transition;
