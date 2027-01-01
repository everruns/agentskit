//! External implementations of narrow core and host execution contracts.

use async_trait::async_trait;
use agentskit_contracts::error::{AgentLoopError, Result};
use agentskit_core::event_emitter::EventEmitter;
use agentskit_core::events::{Event, EventRequest};
use agentskit_core::host::{SessionFileSystemFactory, SessionFileSystemFactoryContext};
use agentskit_core::session_files::SessionFileSystem;
use agentskit_core::{AssembledTurnContext, TurnContextRequest, TurnContextResolver};
use std::sync::Arc;

/// Minimal external observer proving event emission is independently implementable.
pub struct ExternalEventEmitter;

#[async_trait]
impl EventEmitter for ExternalEventEmitter {
    async fn emit(&self, request: EventRequest) -> Result<Event> {
        Ok(request.into_event(agentskit_contracts::typed_id::EventId::new(), 1))
    }
}

/// External host factory proving deployment composition does not leak into core.
pub struct ExternalSessionFileSystemFactory;

#[async_trait]
impl SessionFileSystemFactory for ExternalSessionFileSystemFactory {
    fn name(&self) -> &'static str {
        "external"
    }

    async fn create_session_file_system(
        &self,
        _context: SessionFileSystemFactoryContext,
    ) -> Result<Arc<dyn SessionFileSystem>> {
        Err(AgentLoopError::config(
            "external fixture does not configure a filesystem backend",
        ))
    }
}

/// External narrow resolver proving core reason execution does not require
/// direct access to harness, agent, session, or provider stores.
pub struct ExternalTurnContextResolver;

#[async_trait]
impl TurnContextResolver for ExternalTurnContextResolver {
    async fn resolve_turn_context(
        &self,
        _request: TurnContextRequest,
    ) -> Result<AssembledTurnContext> {
        Err(AgentLoopError::config(
            "external fixture does not configure turn-context stores",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentskit_core::engine::ExecutionContext;

    fn assert_event_contract<T: EventEmitter>() {}
    fn assert_factory_contract<T: SessionFileSystemFactory>() {}
    fn assert_turn_context_contract<T: TurnContextResolver>() {}

    #[test]
    fn narrow_contracts_are_public_without_a_platform_dependency() {
        assert_event_contract::<ExternalEventEmitter>();
        assert_factory_contract::<ExternalSessionFileSystemFactory>();
        assert_turn_context_contract::<ExternalTurnContextResolver>();
        let context = ExecutionContext::new(
            agentskit_contracts::typed_id::SessionId::new(),
            agentskit_contracts::typed_id::TurnId::new(),
            agentskit_contracts::typed_id::MessageId::new(),
        );
        assert!(!context.exec_id.uuid().is_nil());
        assert_eq!(ExternalSessionFileSystemFactory.name(), "external");
        assert!(
            std::any::type_name::<agentskit_core::host::StoreCommandHost>()
                .contains("agentskit_core::host::command_host::StoreCommandHost")
        );
    }
}
