# Hook bundles

Test inputs for the
[`user_hooks`](https://everruns.com/docs/capabilities/user-hooks/)
capability. Review shell commands and permissions before enabling a bundle.

| File | Shape | What it does |
|---|---|---|
| [`block-rm-rf.json`](./block-rm-rf.json) | `user_hooks` config | Block `rm -rf /...` calls on the `bash` tool. |
| [`format-on-edit.json`](./format-on-edit.json) | `user_hooks` config | Run `cargo fmt` and `prettier` after each `edit_file`. |
| [`session-bootstrap.json`](./session-bootstrap.json) | `user_hooks` config | Drop a sentinel file at session start. |
| [`audit-every-tool.json`](./audit-every-tool.json) | `user_hooks` config | Append every tool call to `/workspace/.audit.log`. |
| [`block-secret-prompt.json`](./block-secret-prompt.json) | `user_hooks` config | Block a user prompt that pastes a private key (`user_prompt_submit`). |
| [`turn-end-log.json`](./turn-end-log.json) | `user_hooks` config | Append one line per completed turn to `/workspace/.turn-log` (`turn_end`). |

These fixtures exercise [hook configuration](../../../crates/capabilities/src/capabilities/user_hooks.rs)
and [Bashkit dispatch](../../../crates/integrations/src/bashkit/hook_dispatch.rs).
The supplied patterns illustrate particular cases. Enforce permissions at the
host boundary even when hooks are enabled.
