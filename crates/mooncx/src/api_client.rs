mod builder;

use crate::api_client::builder::Builder;
use crate::v1::V1ApiClient;

/// Default base URL for Moon.cx public API requests.
pub const DEFAULT_API_V1_URL: &str = "https://gw.moon.cx/v1";

/// Moon.cx service client with a versioned API child client.
#[derive(Clone)]
#[non_exhaustive]
pub struct MooncxApiClient {
    /// Moon.cx API execution client.
    pub v1: V1ApiClient,
}

impl MooncxApiClient {
    /// Start configuring a Moon.cx client with the default endpoint.
    pub fn builder() -> Builder { Builder::new() }
}
