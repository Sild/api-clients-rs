# stonfi_api_client

Thin typed wrapper for the [STON.fi API v1 and public export endpoints](https://api.ston.fi/swagger-ui).

Use this crate when an application needs typed access to STON.fi assets, pools,
farms, routers, swap/liquidity simulation, wallet views, stats, transactions, or
public export feeds. The crate does not execute swaps or manage transaction
submission; application code owns wallet signing, retries around business
workflows, persistence, and fallback behavior.

## Usage

```toml
[dependencies]
stonfi_api_client = "0.9"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The minimum supported Rust version (MSRV) is 1.88.

Run requests inside an async Tokio runtime. Pass request parameter structs
directly where `Into<V1Request>` or `Into<ExportRequest>` is implemented, and
match response enums with a wildcard arm.

```rust,no_run
use stonfi_api_client::api_client::StonfiApiClient;
use stonfi_api_client::v1::{PoolsParams, V1Response};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = StonfiApiClient::builder().build()?;
let response = client.v1.exec(PoolsParams::new()).await?;

match response {
    V1Response::Pools(pools) => {
        println!("pools: {}", pools.pool_list.len());
    }
    _ => {
        println!("unexpected STON.fi response variant");
    }
}
# Ok(())
# }
```

### BCMM pools

Use `V1Request::BcmmPools` for BCMM discovery. Both this endpoint and ordinary
pool lookups expose optional `Pool::bcmm` details. The `user_reserve0` and
`user_reserve1` amounts are pool-wide reserves backing LP tokens.

```rust,no_run
use stonfi_api_client::api_client::StonfiApiClient;
use stonfi_api_client::v1::{BcmmParams, BcmmPoolQueryStatus, V1Request, V1Response};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = StonfiApiClient::builder().build()?;
let filters = BcmmParams::new().with_status(BcmmPoolQueryStatus::Bonding);
let response = client.v1.exec(V1Request::BcmmPools(filters)).await?;
if let V1Response::BcmmPools(pools) = response {
    for pool in pools.pool_list {
        if let Some(info) = pool.bcmm {
            println!("{} has virtual quote reserve {}", pool.address, info.virtual_quote_reserve);
        }
    }
}
# Ok(())
# }
```

`V1Request::BcmmAssets` uses the same filters and returns launched assets as
`QueryAsset` values. Time filters use exclusive Unix timestamps in seconds.
The status filter accepts `Bonding` and `Bonded`. Pool responses can also
report `Uninitialized`. Use `V1Request::BcmmFactories` without filters to
retrieve factory addresses, fee shares and creation limits.

### Public export feeds

```rust,no_run
use stonfi_api_client::api_client::StonfiApiClient;
use stonfi_api_client::export::{ExportRequest, ExportResponse};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = StonfiApiClient::builder().build()?;
let response = client.export.exec(ExportRequest::Cmc).await?;

match response {
    ExportResponse::Cmc(pools) => println!("CMC pools: {}", pools.len()),
    _ => println!("unexpected STON.fi export response variant"),
}
# Ok(())
# }
```

## Supported Endpoints

| Group | Method                                        | Supported |
|-------|-----------------------------------------------|----------|
| AMM   | /v1/assets                                    | ✅        |
| AMM   | /v1/assets/query                              | ✅        |
| AMM   | /v1/assets/search                             | ✅        |
| AMM   | /v1/assets/{addr_str}                         | ✅        |
| BCMM  | /v1/bcmm/assets                               | ✅        |
| BCMM  | /v1/bcmm/factories                            | ✅        |
| BCMM  | /v1/bcmm/pools                                | ✅        |
| AMM   | /v1/farms                                     | ✅        |
| AMM   | /v1/farms/by_pool/{pool_addr_str}             | ✅        |
| AMM   | /v1/farms/{addr_str}                          | ✅        |
| AMM   | /v1/jetton/{addr_str}/address                 | ✅        |
| AMM   | /v1/liquidity_provision/simulate              | ✅        |
| AMM   | /v1/markets                                   | ✅        |
| AMM   | /v1/pools/query                               | ✅        |
| AMM   | /v1/pools                                     | ✅        |
| AMM   | /v1/pools/by_market/{asset_0_addr_str}/{asset_1_addr_str} | ✅        |
| AMM   | /v1/pools/{addr_str}                          | ✅        |
| AMM   | /v1/reverse_swap/simulate                     | ✅        |
| AMM   | /v1/routers                                   | ✅        |
| AMM   | /v1/routers/{addr_str}                        | ✅        |
| AMM   | /v1/stats/dex                                 | ✅        |
| AMM   | /v1/stats/fee_accruals                        | ✅        |
| AMM   | /v1/stats/fee_withdrawals                     | ✅        |
| AMM   | /v1/stats/fees                                | ✅        |
| AMM   | /v1/stats/operations                          | ✅        |
| AMM   | /v1/stats/pool                                | ✅        |
| AMM   | /v1/stats/staking                             | ✅        |
| AMM   | /v1/swap/simulate                             | ✅        |
| AMM   | /v1/swap/status                               | ✅        |
| AMM   | /v1/transactions/query                        | ✅        |
| AMM   | /v1/transactions/{hash}/action_tree           | ✅        |
| AMM   | /v1/wallets/{addr_str}/assets                 | ✅        |
| AMM   | /v1/wallets/{addr_str}/assets/{asset_str}     | ✅        |
| AMM   | /v1/wallets/{addr_str}/farms                  | ✅        |
| AMM   | /v1/wallets/{addr_str}/farms/{farm_str}       | ✅        |
| AMM   | /v1/wallets/{addr_str}/fee_vaults             | ✅        |
| AMM   | /v1/wallets/{addr_str}/operations             | ✅        |
| AMM   | /v1/wallets/{addr_str}/pools                  | ✅        |
| AMM   | /v1/wallets/{addr_str}/pools/{pool_str}       | ✅        |
| AMM   | /v1/wallets/{addr_str}/stakes                 | ✅        |
| AMM   | /v1/wallets/{addr_str}/transactions/last      | ✅        |
| Export | /export/cmc/v1                               | ✅        |
| Export | /export/dexscreener/v1/asset/{address}       | ✅        |
| Export | /export/dexscreener/v1/events                | ✅        |
| Export | /export/dexscreener/v1/latest-block          | ✅        |
| Export | /export/dexscreener/v1/pair/{address}        | ✅        |

Public request and response types are marked `#[non_exhaustive]` for semver
headroom. Build public POD structs with `Default::default().with_<field>(...)`
or request parameter `new()` constructors, pass request parameters directly to
`V1ApiClient::exec` or `ExportApiClient::exec` where `Into<V1Request>` or
`Into<ExportRequest>` is implemented, and include a wildcard arm when matching
response enums.

`/v1/pools` no longer accepts the legacy `dex_v2` query parameter. The
`PoolsParams::dex_v2` field and its setter remain available for source
compatibility, but the client does not send the value.

Live API tests hit STON.fi directly. Asset metadata, pool counts, prices,
transaction state, and optional transaction fields can drift with upstream data.

`Pool::is_locked` reports only the pool's lock status. `Pool::router_is_locked`
reports its router's lock status and is only included by the API when `true`.
`Router::is_locked` reports the router's lock status. All three default to `false`
when omitted by the API and apply to single-object and list responses.
