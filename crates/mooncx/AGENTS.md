# Moon.cx v1

- Use `api_client::MooncxApiClient::builder()` and `client.v1.exec(...)` under Tokio.
  An injected executor owns the complete v1 base URL. Propagate `ApiClientsError`.
- Extend `V1Request`, `V1Response`, wire types, dispatch in `src/v1.rs`, the README
  matrix and live tests together. Keep all gateway fields, including nullable
  statistics. CLMM details can repeat `tvlChange24hPct` with different values.
- Preserve group order, `incompleteTypes` and opaque cursors. Leave enrichment,
  range validation, pagination loops and filtering to consumers.
- Run `cargo test -p mooncx_api_client --lib` offline and
  `cargo test -p mooncx_api_client` for live and documentation coverage.
  Follow the root workspace gate before release.
