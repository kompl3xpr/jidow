#[derive(Debug, Clone)]
pub enum RuntimeError {
    // (Expected, Found)
    TypeError(&'static str, &'static str),
    VariableNotFound(String),
    MemberNotFoundInObject(String),
    AttemptToModifyGlobalVar(String),
}