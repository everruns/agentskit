use agentskit_coding::{LspCapability, SandboxCodeHost};
use agentskit_contracts::runtime::capabilities::Capability;
use std::sync::Arc;

fn main() {
    let navigation = LspCapability::new(Arc::new(SandboxCodeHost));
    for tool in navigation.tools() {
        println!("{}", tool.name());
    }
}
