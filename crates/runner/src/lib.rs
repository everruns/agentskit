#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

use std::{fmt, num::NonZeroUsize, ops::ControlFlow};

/// The reason a bounded run failed to return an output.
#[derive(Debug, PartialEq, Eq)]
pub enum RunError<E> {
    /// Every allowed step completed without producing a final output.
    Exhausted { steps: usize },
    /// A step failed. Step numbers are one-based.
    Step { step: usize, source: E },
}

impl<E: fmt::Display> fmt::Display for RunError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exhausted { steps } => write!(f, "step budget exhausted after {steps} steps"),
            Self::Step { step, source } => write!(f, "step {step} failed: {source}"),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for RunError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Exhausted { .. } => None,
            Self::Step { source, .. } => Some(source),
        }
    }
}

/// Run a caller-provided step until it returns an output, fails, or exhausts
/// the budget. A failed or completed step is never called again.
///
/// Steps receive their one-based index. Use [ControlFlow::Continue] to request
/// another step and [ControlFlow::Break] to return the final output.
/// The budget limits calls, not elapsed time or external side effects.
pub fn run_with_budget<T, E>(
    budget: NonZeroUsize,
    mut step: impl FnMut(usize) -> Result<ControlFlow<T>, E>,
) -> Result<T, RunError<E>> {
    for index in 1..=budget.get() {
        match step(index).map_err(|source| RunError::Step {
            step: index,
            source,
        })? {
            ControlFlow::Break(output) => return Ok(output),
            ControlFlow::Continue(()) => {}
        }
    }
    Err(RunError::Exhausted {
        steps: budget.get(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    #[test]
    fn stops_immediately_on_completion() {
        let mut visited = Vec::new();
        let result = run_with_budget(NonZeroUsize::new(5).unwrap(), |index| {
            visited.push(index);
            Ok::<_, Infallible>(if index == 2 {
                ControlFlow::Break("done")
            } else {
                ControlFlow::Continue(())
            })
        });
        assert_eq!(result, Ok("done"));
        assert_eq!(visited, [1, 2]);
    }

    #[test]
    fn exhaustion_does_not_execute_an_extra_step() {
        let mut visited = Vec::new();
        let result = run_with_budget(NonZeroUsize::new(2).unwrap(), |index| {
            visited.push(index);
            Ok::<_, Infallible>(ControlFlow::<()>::Continue(()))
        });
        assert_eq!(result, Err(RunError::Exhausted { steps: 2 }));
        assert_eq!(visited, [1, 2]);
    }

    #[test]
    fn failure_preserves_source_and_does_not_retry() {
        let mut visited = Vec::new();
        let result = run_with_budget(NonZeroUsize::new(4).unwrap(), |index| {
            visited.push(index);
            if index == 2 {
                Err("tool unavailable")
            } else {
                Ok(ControlFlow::<()>::Continue(()))
            }
        });
        assert_eq!(
            result,
            Err(RunError::Step {
                step: 2,
                source: "tool unavailable"
            })
        );
        assert_eq!(visited, [1, 2]);
    }

    #[test]
    fn completion_on_last_step_is_successful() {
        let result = run_with_budget(NonZeroUsize::MIN, |_| {
            Ok::<_, Infallible>(ControlFlow::Break(42))
        });
        assert_eq!(result, Ok(42));
    }
}
