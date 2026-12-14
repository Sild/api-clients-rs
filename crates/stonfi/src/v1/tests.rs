use super::{BcmmParams, BcmmPoolQueryStatus, BcmmStatus, Pool, PoolResponse};
use anyhow::{Context, Result};
use serde_json::json;

#[test]
fn test_bcmm_filters_use_wire_names_and_omit_unset_bounds() -> Result<()> {
    let params = BcmmParams::new()
        .with_factory_address("factory".to_string())
        .with_status(BcmmPoolQueryStatus::Bonded)
        .with_created_after(1_790_000_000)
        .with_bonded_before(1_800_000_000);
    assert_eq!(
        serde_json::to_value(params)?,
        json!({
            "factory_address": "factory",
            "status": "bonded",
            "created_after": 1_790_000_000,
            "bonded_before": 1_800_000_000,
        })
    );
    Ok(())
}

#[test]
fn test_pool_optional_bcmm_state() -> Result<()> {
    let mut response = json!({ "pool": Pool::default() });
    assert!(response["pool"].get("bcmm").is_none());
    assert!(serde_json::from_value::<PoolResponse>(response.clone())?.pool.bcmm.is_none());

    response["pool"]["bcmm"] = json!({
        "status": "uninitialized",
        "quote_is_token0": false,
        "virtual_quote_reserve": "1000000000000000000000000",
        "bonding_quote_amount": "0",
        "integral_liquidity": "0",
        "expect_first_buy": false,
        "first_buy_quote_amount": "0",
        "creator_share_bps": 0,
        "creator_fee_quote": "0",
        "launchpad_fee_quote": "0",
        "user_reserve0": "0",
        "user_reserve1": "0"
    });
    let pool = serde_json::from_value::<PoolResponse>(response)?.pool;
    let info = pool.bcmm.context("missing BCMM state")?;
    assert_eq!(info.status, BcmmStatus::Uninitialized);
    assert_eq!(info.virtual_quote_reserve, "1000000000000000000000000");
    assert_eq!(info.created_at, None);
    assert_eq!(info.bonded_at, None);
    Ok(())
}
