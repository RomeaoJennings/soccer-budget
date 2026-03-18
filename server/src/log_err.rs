use axum::http::StatusCode;
use tracing::error;

pub trait LogErr<T> {
    fn log_err(self, status: StatusCode) -> Result<T, StatusCode>;
}

impl<T, E: std::fmt::Debug> LogErr<T> for Result<T, E> {
    fn log_err(self, status: StatusCode) -> Result<T, StatusCode> {
        self.inspect_err(|e| error!("{e:?}"))
            .map_err(|_| status)
    }
}
