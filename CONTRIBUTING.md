# Contributing

Install rustup, just and Python 3.11 or later. Run `just` to list recipes.
Run `just check` from the repository root before sharing a commit.

## Direct changes

Start from current main. Keep commits focused and explain why behavior changes.
Use a `verify/<topic>` branch to run CI on the candidate without a pull request.
Fast-forward main only after that exact commit passes. If main advanced, integrate
the changes and verify again. Never force-push main. Check main after pushing.

## Releases

The manual tag workflow publishes only the bounded runner. Verify the root
package version and CI on the tagged commit. Use the trusted publisher and keep
long-lived registry tokens out of the repository. Framework development does
not require publishing the runner.
