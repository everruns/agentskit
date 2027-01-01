# Bike shop

Check inventory once across a retry. See the [walkthrough](../../docs/quickstart.md) for the optional live mode.

From the repository root run

```sh
cargo run --locked -p example-bike-shop
```

Expected output ends with `Stock lookups: 1 (0 more on retry)`. The assertions check the saved response and tool counter. [Read the source](src/main.rs).
