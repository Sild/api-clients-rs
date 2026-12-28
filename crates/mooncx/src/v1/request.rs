use derive_more::From;
use derive_setters::Setters;
use serde::Serialize;

/// A single Moon.cx gateway request.
#[derive(Clone, Debug, From)]
#[non_exhaustive]
pub enum V1Request {
    /// List grouped pool summaries.
    #[from(skip)]
    Pools,
    /// Fetch CLMM details by pool address (the summary's ID).
    #[from(skip)]
    ClmmPool(String),
    /// Fetch one page of Mempad launches.
    MempadLaunches(MempadLaunchesParams),
}

/// Omitted parameters use gateway defaults.
#[derive(Clone, Debug, Default, Serialize, Setters)]
#[setters(prefix = "with_", strip_option, into)]
#[non_exhaustive]
pub struct MempadLaunchesParams {
    /// Gateway sort key, e.g. `newest`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Requested page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[setters(into = false)]
    pub limit: Option<u16>,
    /// Opaque next cursor from the preceding response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}
