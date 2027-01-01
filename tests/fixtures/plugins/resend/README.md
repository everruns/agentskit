# Resend plugin fixture

The [compiler test](../../../../crates/core/src/plugins/compiler.rs) loads this directory locally. Running the tests does not send email or authorize access to a Resend account.

## What It Includes

- `plugin.json` and `mcp.json`, portable Agent Plugins v1 metadata
- `.claude-plugin/plugin.json`, Claude Code plugin manifest
- `.mcp.json`, the Resend remote MCP server. The `"auth": "oauth"` field is
  an Everruns extension marking the server as OAuth-authenticated; other
  hosts (Claude Code, Cursor) ignore it and negotiate OAuth at the protocol
  level on 401.
- `skills/resend/SKILL.md`, email-sending guidance for the agent
- `commands/send-email.md`, `/send-email` command
