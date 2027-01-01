// Session SQL database types
//
// Re-exports from core. The canonical type definitions live in
// agentskit_core::session_sqldb. This module keeps backward compatibility.

pub use agentskit_contracts::session_sqldb::{
    ColumnSchema, DatabaseInfo, SqlExecuteResult, SqlQueryResult, TableSchema,
};
