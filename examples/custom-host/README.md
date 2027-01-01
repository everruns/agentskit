# Host-owned session

Share an in-memory authority between two engines. This demonstrates session identity across engines in a single process.

From the repository root run

```sh
cargo run --locked -p example-custom-host
```

The recovered event count must be positive. A process restart would drop this in-memory store. [Read the source](src/main.rs).
