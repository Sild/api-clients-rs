# mooncx_api_client

Typed Moon.cx gateway v1 requests for Rust 1.88+ and Tokio. No feature flags.

```toml
[dependencies]
mooncx_api_client = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```no_run
use mooncx_api_client::api_client::MooncxApiClient;
use mooncx_api_client::v1::{MempadLaunchesParams, V1Request, V1Response};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = MooncxApiClient::builder().build()?;
    if let V1Response::Pools(index) = client.v1.exec(V1Request::Pools).await? {
        println!("Incomplete types: {:?}", index.incomplete_types);
        for pool in index.groups.iter().flat_map(|group| &group.pools) {
            if pool.kind == "CLMM" {
                let detail = client.v1.exec(V1Request::ClmmPool(pool.id.clone())).await?;
                if let V1Response::ClmmPool(detail) = detail {
                    println!("{} ranges", detail.clmm.ranges.len());
                }
                break;
            }
        }
    }
    let params = MempadLaunchesParams::default().with_sort("newest").with_limit(100);
    if let V1Response::MempadLaunches(page) = client.v1.exec(params).await? {
        println!("Next cursor: {:?}", page.next_cursor);
    }
    Ok(())
}
```

| Request | GET path under `https://gw.moon.cx/v1` | Response |
|---|---|---|
| `Pools` | `/pools` | Grouped summaries and incomplete types |
| `ClmmPool(address)` | `/pools/clmm/{address}` | Summary, eligibility, ranges and bins |
| `MempadLaunches(params)` | `/mempad/launches` | One page with optional `sort`, `limit` and `cursor` |

Pass the previous page's `next_cursor` to `with_cursor`. Callers own pagination,
filtering, caching and catalog assembly. CLMM details use the last value when
the gateway repeats `tvlChange24hPct`.

Use `with_api_url` with a v1 base URL without a trailing slash. An injected
`with_executor` takes precedence and supplies its own v1 base URL.
Handle `api_clients_core::ApiClientsError` for invalid parameters, transport,
HTTP status and decoding failures.
