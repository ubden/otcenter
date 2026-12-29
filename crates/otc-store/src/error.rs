pub type StoreResult<T> = Result<T, StoreError>;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("{0} not found")]
    NotFound(&'static str),
    /// A stable code the UI translates, such as `username_taken`.
    #[error("conflict: {0}")]
    Conflict(&'static str),
    #[error("invalid: {0}")]
    Invalid(&'static str),
    #[error("database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("i/o: {0}")]
    Io(#[from] std::io::Error),
    #[error("history: {0}")]
    Git(String),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("encryption: {0}")]
    Crypto(&'static str),
    #[error("background task failed")]
    Task,
}
