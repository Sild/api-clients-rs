//! Moon.cx wire fields retain upstream units, percentage values and status strings.
#![allow(missing_docs, reason = "raw field names mirror the gateway JSON contract")]

use serde::{Deserialize, Serialize};

/// Token metadata, including the native token sentinel.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Token {
    pub symbol: String,
    pub name: Option<String>,
    pub address: Option<String>,
    pub decimals: Option<u32>,
    pub image: Option<String>,
    pub color: Option<String>,
    pub verified: bool,
    pub suspicious: bool,
}

/// Aggregate statistics and pools for a token pair and pool type.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PoolGroup {
    pub token0: Token,
    pub token1: Token,
    #[serde(rename = "type")]
    pub kind: String,
    pub tvl_usd: f64,
    pub volume_24h_usd: f64,
    pub volume_7d_usd: f64,
    pub fees_24h_usd: f64,
    pub apr_pct: Option<f64>,
    pub price_change_24h_pct: Option<f64>,
    pub tvl_change_24h_pct: Option<f64>,
    pub price: Option<f64>,
    pub pools: Vec<Pool>,
}

/// Individual pool summary. Use the ID for CLMM detail requests.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Pool {
    pub id: String,
    pub token0: Token,
    pub token1: Token,
    #[serde(rename = "type")]
    pub kind: String,
    pub tvl_usd: f64,
    pub volume_24h_usd: f64,
    pub volume_7d_usd: f64,
    pub fees_24h_usd: f64,
    pub apr_pct: Option<f64>,
    pub price_change_24h_pct: Option<f64>,
    pub tvl_change_24h_pct: Option<f64>,
    pub price: Option<f64>,
    pub fee_bps: u32,
    pub protocol_fee_bps: u32,
    pub total_fee_bps: u32,
    pub bin_step: Option<u32>,
    pub initiator: Option<String>,
    pub tvl_estimated: bool,
}

/// Gateway evaluation of volume and holder requirements.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PointsEligibility {
    pub eligible: bool,
    pub locked_eligible: bool,
    pub reasons: Vec<String>,
    pub volume_24h_usd: f64,
    pub min_volume_usd: f64,
    pub holders0: Option<u64>,
    pub holders1: Option<u64>,
    pub min_holders: u64,
}

/// Concentrated liquidity data for one pool.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Clmm {
    pub bin_step: u32,
    pub positions_count: u64,
    pub utilization_pct: Option<f64>,
    pub bins_warmed: bool,
    pub ranges: Vec<ClmmRange>,
}

/// Range contract and its current bin state.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ClmmRange {
    pub range_num: i16,
    pub address: String,
    pub bin_from: i32,
    pub bin_to: i32,
    pub current_bin_id: i32,
    pub current_price: Option<f64>,
    pub bins: Vec<ClmmBin>,
}

/// Liquidity and price bounds of one bin.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ClmmBin {
    pub bin_id: i32,
    pub price_low: f64,
    pub price_high: f64,
    pub price: f64,
    pub liquidity_usd: f64,
    pub amount_x: f64,
    pub amount_y: f64,
    pub is_active: bool,
}

/// Launch metadata, activity and pricing. Timestamps are Unix seconds.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MempadLaunch {
    pub id: String,
    pub curve_address: String,
    pub name: String,
    pub symbol: String,
    pub decimals: u32,
    pub image_url: Option<String>,
    pub image_cid: Option<String>,
    pub description: Option<String>,
    pub creator: String,
    pub launched_at: u64,
    pub status: String,
    pub graduated: bool,
    pub pool_address: Option<String>,
    pub raised_ton: f64,
    pub target_ton: f64,
    pub progress_pct: f64,
    pub price_ton: Option<f64>,
    pub price_usd: Option<f64>,
    pub mcap_usd: Option<f64>,
    pub price_basis: String,
    pub change_24h_pct: Option<f64>,
    pub volume_24h_ton: f64,
    pub volume_24h_usd: Option<f64>,
    pub trades_24h: u64,
    pub holders: u64,
    pub top_holder_pct: Option<f64>,
    pub last_trade_at: Option<u64>,
    pub fee_bps: MempadFees,
    pub spark: Vec<f64>,
    pub stale: bool,
}

/// Launch fees in basis points.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MempadFees {
    pub pool: u32,
    pub trade: u32,
    pub creator: u32,
}
