use thiserror::Error;

/// Unified error type for VeloceOS Core and all dependent applications/CLIs.
#[derive(Debug, Error)]
pub enum VeloceError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("configuration error: {0}")]
    Config(String),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("application not found: '{0}'")]
    AppNotFound(String),

    #[error("ambiguous application query '{query}': {candidates} matching candidates")]
    AmbiguousApp { query: String, candidates: usize },

    #[error("command not found: '{0}'")]
    CommandNotFound(String),

    #[error("failed to launch '{target}': {reason}")]
    LaunchFailed { target: String, reason: String },

    #[error("system command failed ({command}): {reason}")]
    SystemCommand { command: String, reason: String },

    #[error("metric unavailable: {0}")]
    MetricUnavailable(String),
}

pub type Result<T> = std::result::Result<T, VeloceError>;
