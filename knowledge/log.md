# Updates

## 2027-01-02

- Ported [Daytona v2 and legacy recovery](../crates/integrations/src/daytona/SPEC.md) from Everruns #6292, #6304 and #6308 with bounded requests from #6235. Added [offline checks](verification.md) for policy application and shared query encoding (#6297).

## 2027-01-01

- Added [standalone agentd](verification.md#standalone-daemon) to CI using the daemon’s native Agentskit imports and locked third-party dependencies.

- Generate [payload schemas](../docs/events.md) from the decoder mapping and include the four session task events in the public vocabulary.
- Separated [scheduled live checks](verification.md) from offline verification so pushes never trigger paid requests.

## 2026-12-31

- Established the [distribution boundary](boundary.md) and direct verification workflow.
- Imported the independent framework and documented [session authority](execution.md)
  and [host qualification](verification.md).
- Connected the [Everruns file history](boundary.md#follow-the-source-history) to the extraction and retained upstream commit references.

- Unified the [workspace](boundary.md) around the agentskit facade, a dependency-free runner and standalone example applications.
- Added [example and API checks](verification.md) and documented the [event envelope](../docs/events.md).
