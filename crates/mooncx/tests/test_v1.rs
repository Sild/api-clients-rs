use anyhow::{bail, ensure, Context};
use mooncx_api_client::api_client::MooncxApiClient;
use mooncx_api_client::v1::{MempadLaunchesParams, V1Request, V1Response};

#[tokio::test]
async fn test_pools_and_clmm_detail() -> anyhow::Result<()> {
    let client = MooncxApiClient::builder().build()?;
    let V1Response::Pools(index) = client.v1.exec(V1Request::Pools).await? else {
        bail!("expected the pool index");
    };
    let pool = index
        .groups
        .into_iter()
        .flat_map(|g| g.pools)
        .find(|pool| pool.kind.eq_ignore_ascii_case("clmm"))
        .context("gateway returned no CLMM pool for detail lookup")?;
    let V1Response::ClmmPool(detail) = client.v1.exec(V1Request::ClmmPool(pool.id.clone())).await? else {
        bail!("expected CLMM details");
    };
    ensure!(detail.pool.id == pool.id);
    ensure!(detail.clmm.ranges.iter().all(|range| !range.address.is_empty()));
    Ok(())
}

#[tokio::test]
async fn test_mempad_pages() -> anyhow::Result<()> {
    let client = MooncxApiClient::builder().build()?;
    let params = MempadLaunchesParams::default().with_sort("newest").with_limit(2);
    let V1Response::MempadLaunches(page) = client.v1.exec(params.clone()).await? else {
        bail!("expected a launch page");
    };
    ensure!(page.items.len() <= 2);
    if let Some(cursor) = page.next_cursor {
        let V1Response::MempadLaunches(next) = client.v1.exec(params.with_cursor(cursor.clone())).await? else {
            bail!("expected another launch page");
        };
        ensure!(next.next_cursor.as_ref() != Some(&cursor));
    }
    Ok(())
}
