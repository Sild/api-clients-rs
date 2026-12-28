use super::types::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The payload corresponding to the requested endpoint.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum V1Response {
    /// Grouped pool summaries.
    Pools(PoolsResponse),
    /// Detailed CLMM pool including ranges and bins.
    ClmmPool(Box<ClmmPoolResponse>),
    /// One page of launches.
    MempadLaunches(MempadLaunchesResponse),
}

/// Pool index including any upstream gaps.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PoolsResponse {
    /// Groups in gateway order.
    pub groups: Vec<PoolGroup>,
    /// Pool types the gateway could not fully index.
    pub incomplete_types: Vec<String>,
}

/// A CLMM pool with its summary fields flattened on the wire.
/// The gateway can emit `tvlChange24hPct` twice (even null followed by a number).
/// As in a JSON object map, the final value takes precedence.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(remote = "Self", rename_all = "camelCase")]
#[non_exhaustive]
pub struct ClmmPoolResponse {
    /// Fields shared with the pool index.
    #[serde(flatten)]
    pub pool: Pool,
    /// Pool contract address.
    pub address: String,
    /// Gateway timestamp in RFC 3339 format.
    pub created_at: Option<String>,
    /// Seven-day annualized percentage rate.
    pub apr_7d_pct: Option<f64>,
    /// Daily volume change in percent.
    pub volume_change_24h_pct: Option<f64>,
    /// Daily fee change in percent.
    pub fees_change_24h_pct: Option<f64>,
    /// Points program eligibility and thresholds.
    pub points_eligibility: PointsEligibility,
    /// Range and bin data.
    pub clmm: Clmm,
}

// The remote derive supplies the field mapping after duplicate JSON keys are resolved.
impl Serialize for ClmmPoolResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { Self::serialize(self, serializer) }
}

impl<'de> Deserialize<'de> for ClmmPoolResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(serde_json::Value::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// A Mempad launch page and the TON/USD reference used for it.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MempadLaunchesResponse {
    /// Launches in gateway order, including graduated launches.
    pub items: Vec<MempadLaunch>,
    /// Opaque continuation token, absent or null at the end.
    pub next_cursor: Option<String>,
    /// Total matching launches across pages.
    pub total: u64,
    /// Reference price in USD.
    pub ton_usd: Option<f64>,
    /// Age of the reference in seconds.
    pub ton_usd_age_sec: Option<u64>,
    /// Whether the gateway marks the reference as stale.
    pub ton_usd_stale: bool,
}
