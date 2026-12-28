use super::MempadLaunchesParams;

#[test]
fn test_launch_cursor_encoding() -> anyhow::Result<()> {
    let params = MempadLaunchesParams::default().with_sort("newest").with_limit(100);
    assert_eq!(serde_qs::to_string(&params)?, "sort=newest&limit=100");
    assert_eq!(serde_qs::to_string(&params.with_cursor("a+b&c="))?, "sort=newest&limit=100&cursor=a%2Bb%26c%3D");
    Ok(())
}

#[test]
fn test_clmm_repeated_tvl_change() -> anyhow::Result<()> {
    let detail: super::ClmmPoolResponse = serde_json::from_str(
        r#"{
        "id":"pool","address":"pool","type":"CLMM",
        "token0":{"symbol":"A","verified":true,"suspicious":false},
        "token1":{"symbol":"B","verified":false,"suspicious":false},
        "feeBps":8,"protocolFeeBps":2,"totalFeeBps":10,"tvlEstimated":false,
        "tvlUsd":10,"volume24hUsd":1,"volume7dUsd":3,"fees24hUsd":0,
        "tvlChange24hPct":null,"apr7dPct":0.4,"tvlChange24hPct":0,
        "pointsEligibility":{"eligible":false,"lockedEligible":false,"reasons":["low_volume"],
          "volume24hUsd":1,"minVolumeUsd":1000,"minHolders":1000},
        "clmm":{"binStep":100,"positionsCount":0,"binsWarmed":false,"ranges":[]}
    }"#,
    )?;
    assert_eq!(detail.pool.tvl_change_24h_pct, Some(0.0));
    assert_eq!(detail.apr_7d_pct, Some(0.4));
    Ok(())
}

#[tokio::test]
async fn test_clmm_address_must_be_one_segment() -> anyhow::Result<()> {
    use crate::api_client::MooncxApiClient;
    use api_clients_core::ApiClientsError;
    let client = MooncxApiClient::builder().with_api_url("http://127.0.0.1:9".into()).build()?;
    for address in ["", "../pools", "pool?limit=1", "pool%2Fother"] {
        let result = client.v1.exec(super::V1Request::ClmmPool(address.into())).await;
        assert!(matches!(result, Err(ApiClientsError::InvalidArgs(_))));
    }
    Ok(())
}
