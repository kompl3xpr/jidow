use std::fmt::Display;

#[derive(Debug, Clone)]
pub enum RuntimeError {
    // (Expected, Found)
    TypeError(&'static str, &'static str),
    VariableNotFound(String),
    MemberNotFoundInObject(String),
    AttemptToModifyGlobalVar(String),
    AttemptToShadowGlobalVar(String),
    IndexOutOfBounds(i32),
}

impl Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for RuntimeError {}
