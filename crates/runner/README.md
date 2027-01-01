# Agentskit Runner

Run `cargo test --locked -p agentskit-runner` from the workspace root. The framework re-exports `run_with_budget` and calls its error `BudgetError`.

A step may continue, produce an output, or return an error. The runner calls
at most the specified number of steps and never retries a failed step.

```rust
use agentskit_runner::run_with_budget;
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
external effects. The caller retains responsibility for those boundaries.
