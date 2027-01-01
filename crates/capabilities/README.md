# agentskit-capabilities

For application-level capability selection start with the [builder example](../agentskit/examples/capability_configuration.rs). The [built-in policies](../core/src/builtins/) live in core.

The portable registry combines tools with host-provided services. Enable
`environment-capabilities` to add filesystem and web integration support.
Select A2A, AG-UI and sandbox adapters explicitly. The default application
build does not load this package.

Use [PlatformStore](src/platform_store.rs) for session delegation. The host
must enforce access checks for each operation. The hosted integration
catalog and embedded product docs are outside the standalone profile.
