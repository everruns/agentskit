use agentskit_contracts::runtime::events::{EventData, VALID_EVENT_TYPES};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use utoipa::ToSchema;

fn generate() -> Value {
    let mut schema: Value = serde_json::from_str(include_str!("../envelope.json")).unwrap();
    schema["properties"]["type"]["enum"] = json!(VALID_EVENT_TYPES);
    let mut components = Vec::new();
    EventData::schemas(&mut components);
    let defs = components.into_iter().collect::<BTreeMap<_, _>>();
    schema["$defs"] = json!(defs);
    let mapping = EventData::payload_schemas()
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    assert_eq!(mapping.len(), VALID_EVENT_TYPES.len());
    let mut conditions = Vec::new();
    for &name in VALID_EVENT_TYPES {
        let payload = &mapping[name];
        assert!(defs.contains_key(payload), "{payload}");
        conditions.push(json!({
            "if": {"properties": {"type": {"const": name}}},
            "then": {"properties": {"data": {"$ref": format!("#/$defs/{payload}")}}}
        }));
    }
    schema["allOf"] = Value::Array(conditions);
    rewrite_refs(&mut schema["$defs"]);
    schema.sort_all_objects();
    schema
}

// Utoipa uses OpenAPI component paths. Resolve them in this standalone document.
fn rewrite_refs(schema: &mut Value) {
    match schema {
        Value::Object(fields) => {
            if let Some(Value::String(reference)) = fields.get_mut("$ref") {
                *reference = reference.replacen("#/components/schemas/", "#/$defs/", 1);
            }
            fields.values_mut().for_each(rewrite_refs);
        }
        Value::Array(items) => items.iter_mut().for_each(rewrite_refs),
        _ => {}
    }
}

#[test]
fn schema_is_current() {
    let schema = generate();
    let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/event.schema.json");
    if std::env::var("WRITE_EVENT_SCHEMA").as_deref() == Ok("1") {
        std::fs::write(path, &text).unwrap();
    }
    assert!(
        std::fs::read_to_string(path).unwrap() == text,
        "run just event-schema"
    );
    let validator = jsonschema::validator_for(&schema).unwrap();
    let mut event = json!({
        "id":"e", "session_id":"s", "type":"turn.started", "ts":"2026-01-01T00:00:00Z",
        "context":{}, "data":{"turn_id":"t","input_message_id":"m"}
    });
    assert!(validator.is_valid(&event));
    event["type"] = json!("tool.started");
    assert!(!validator.is_valid(&event));
    event["type"] = json!("turn.started");
    event["data"] = json!({"banana":42});
    assert!(!validator.is_valid(&event));
}
