# Agentskit

Small, provider-neutral Rust building blocks for agent execution, maintained by Everruns.

The initial library provides a bounded step runner for applications that need
a deterministic stopping rule around their own agent or tool logic. It does
not choose a model, execute tools automatically, or manage persistence. It
has no external dependencies and makes no network calls.

Add it to a Rust project:

```sh
cargo add agentskit
```

## Bounded execution

A step may continue, produce an output, or return an error. The runner calls
at most the specified number of steps and never retries a failed step.

```rust
use agentskit::run_with_budget;
use std::{convert::Infallible, num::NonZeroUsize, ops::ControlFlow};

let mut state = 0;
let output = run_with_budget(NonZeroUsize::new(4).unwrap(), |_| {
    state += 1;
    Ok::<_, Infallible>(if state == 3 {
        ControlFlow::Break(state)
    } else {
        ControlFlow::Continue(())
    })
});
assert_eq!(output, Ok(3));
```

A step budget does not guarantee a time limit, durable recovery, or exactly-once
external effects; the caller retains responsibility for those boundaries.

## Releases

The initial version is published manually. Subsequent releases use the
repository's OIDC trusted publisher. After updating the version and passing
CI, tag the exact commit and manually dispatch the release workflow against
that tag. No long-lived registry token is required in GitHub Actions.

MIT licensed.
