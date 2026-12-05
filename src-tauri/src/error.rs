use thiserror::Error;

/// 面向命令层的统一错误类型。所有变体都会被转换成可直接展示给用户的中文信息。
#[derive(Debug, Error)]
pub enum AppError {
    #[error("导出失败：{0}")]
    Export(String),

    #[error("{0}")]
    Invalid(String),
}

pub type AppResult<T> = Result<T, AppError>;
