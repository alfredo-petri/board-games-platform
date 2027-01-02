use serde_json::Value;

/// The same text for every valid document with the same content. The order of the keys is explicit
/// because another crate can turn on `preserve_order`.
pub fn write(node: &Value) -> String {
    match node {
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(write).collect();
            format!("[{}]", items.join(","))
        }
        Value::Object(fields) => {
            let mut names: Vec<&String> = fields.keys().collect();
            names.sort_unstable();
            let fields: Vec<String> = names
                .into_iter()
                .map(|name| format!("\"{name}\":{}", write(&fields[name])))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
        _ => node.to_string(),
    }
}
