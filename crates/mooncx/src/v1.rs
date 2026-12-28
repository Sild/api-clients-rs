mod request;
mod response;
#[cfg(test)]
mod tests;
mod types;

use api_clients_core::{ApiClientsError, ApiClientsResult, Executor};
pub use request::*;
pub use response::*;
use std::sync::Arc;
pub use types::*;

/// Executes typed Moon.cx v1 requests.
#[derive(Clone)]
pub struct V1ApiClient {
    executor: Arc<Executor>,
}

impl V1ApiClient {
    pub(crate) fn new(executor: Arc<Executor>) -> Self { Self { executor } }

    /// Fetch a single response without filtering pools or following cursors.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid path segment, failed request or malformed response.
    pub async fn exec(&self, request: impl Into<V1Request>) -> ApiClientsResult<V1Response> {
        Ok(match request.into() {
            V1Request::Pools => V1Response::Pools(self.executor.exec_get("pools").await?),
            V1Request::ClmmPool(address) => {
                if address.is_empty()
                    || !address.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':'))
                {
                    return Err(ApiClientsError::InvalidArgs("expected a single pool address".into()));
                }
                V1Response::ClmmPool(self.executor.exec_get(&format!("pools/clmm/{address}")).await?)
            }
            V1Request::MempadLaunches(params) => {
                V1Response::MempadLaunches(self.executor.exec_get_extra("mempad/launches", &params, &[]).await?)
            }
        })
    }
}
