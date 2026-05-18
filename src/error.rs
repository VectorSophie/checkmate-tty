use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Replay error: {0}")]
    Replay(String),

    #[error("Chess error: {0}")]
    Chess(String),
}

pub type Result<T> = std::result::Result<T, AppError>;
