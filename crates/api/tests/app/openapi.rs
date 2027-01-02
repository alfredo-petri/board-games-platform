use std::fs;

use regex::Regex;
use saphyr::{LoadableYamlNode, Scalar, Yaml};
use serde_json::{Map, Value};
use time::{Date, Month};

use crate::support::Reply;

/// Every HTTP method with a meaning for the routes of the API.
pub const METHODS: [&str; 7] = ["DELETE", "GET", "HEAD", "OPTIONS", "PATCH", "POST", "PUT"];

/// The contract, read from the document that the client also uses.
pub struct OpenApi(Value);

impl OpenApi {
    /// From the name of a document in the folder of contracts.
    pub fn load(name: &str) -> Self {
        let path = format!("{}/../../contracts/{name}", env!("CARGO_MANIFEST_DIR"));
        let text = fs::read_to_string(path).expect("read the contract");
        let documents = Yaml::load_from_str(&text).expect("the contract is YAML");
        Self(to_json(&documents[0]))
    }

    /// The declared paths, each with its methods in alphabetical order.
    pub fn operations(&self) -> Vec<(&str, Vec<&'static str>)> {
        let paths = self.0["paths"].as_object().expect("the contract has paths");
        paths
            .iter()
            .map(|(path, operations)| {
                let declared = METHODS
                    .into_iter()
                    .filter(|method| operations.get(method.to_lowercase()).is_some())
                    .collect();
                (path.as_str(), declared)
            })
            .collect()
    }

    /// Checks the status, the headers and the body of a response to this request.
    pub fn check(&self, method: &str, path: &str, reply: &Reply) -> Result<(), String> {
        let status = reply.status.to_string();
        let operation = &self.0["paths"][path][method.to_lowercase()];
        let declared = operation["responses"]
            .get(&status)
            .or_else(|| self.0["x-fallback-responses"].get(&status))
            .ok_or_else(|| format!("status {status} is not declared"))?;
        let declared = self.resolve(declared)?;

        let headers = declared["headers"].as_object();
        for (name, header) in headers.ok_or("the contract declares no headers")? {
            let values = reply.header(&name.to_lowercase());
            let [value] = values[..] else {
                return Err(format!("{name} appears {} times", values.len()));
            };
            let schema = &self.resolve(header)?["schema"];
            self.check_value(schema, &Value::from(value))
                .map_err(|problem| format!("{name}: {problem}"))?;
        }

        let content_types = reply.header("content-type");
        let [content_type] = content_types[..] else {
            return Err("there is not exactly one Content-Type".to_owned());
        };
        let media = declared["content"]
            .get(content_type)
            .ok_or_else(|| format!("Content-Type {content_type} is not declared"))?;
        self.check_value(&media["schema"], &reply.body)
    }

    fn resolve<'a>(&'a self, node: &'a Value) -> Result<&'a Value, String> {
        let Some(reference) = node.get("$ref") else {
            return Ok(node);
        };
        let pointer = reference.as_str().and_then(|text| text.strip_prefix('#'));
        let target = pointer.and_then(|pointer| self.0.pointer(pointer));
        target.ok_or_else(|| format!("{reference} does not exist"))
    }

    /// Supports only the keywords of the contract and refuses any other.
    fn check_value(&self, schema: &Value, value: &Value) -> Result<(), String> {
        let schema = self.resolve(schema)?;
        let keywords = schema.as_object().ok_or("the schema is not an object")?;
        for (keyword, rule) in keywords {
            let accepted = match keyword.as_str() {
                "description" | "example" => true,
                "type" => match rule.as_str() {
                    Some("object") => value.is_object(),
                    Some("string") => value.is_string(),
                    Some("integer") => value.is_i64() || value.is_u64(),
                    _ => return Err(format!("the type {rule} is not supported")),
                },
                "const" => value == rule,
                "enum" => rule.as_array().is_some_and(|all| all.contains(value)),
                "minimum" => value.as_i64() >= rule.as_i64(),
                "maximum" => value.as_i64().is_some() && value.as_i64() <= rule.as_i64(),
                "minLength" => length(value) >= rule.as_u64(),
                "maxLength" => length(value).is_some() && length(value) <= rule.as_u64(),
                "pattern" => {
                    let pattern = Regex::new(rule.as_str().unwrap_or_default());
                    let pattern = pattern.map_err(|error| error.to_string())?;
                    value.as_str().is_some_and(|text| pattern.is_match(text))
                }
                "format" => match rule.as_str() {
                    // The pattern of the contract is stricter.
                    Some("uuid") => true,
                    Some("date-time") => value.as_str().is_some_and(is_calendar_date),
                    _ => return Err(format!("the format {rule} is not supported")),
                },
                "required" => {
                    let names = rule.as_array().ok_or("required is not a list")?;
                    let mut names = names.iter().filter_map(Value::as_str);
                    names.all(|name| value.get(name).is_some())
                }
                "additionalProperties" => {
                    if rule != &Value::Bool(false) {
                        return Err("additionalProperties must be false".to_owned());
                    }
                    let fields = value.as_object().into_iter().flatten();
                    let mut names = fields.map(|(name, _)| name);
                    names.all(|name| schema["properties"].get(name).is_some())
                }
                "properties" => {
                    for (name, property) in rule.as_object().into_iter().flatten() {
                        if let Some(field) = value.get(name) {
                            self.check_value(property, field)
                                .map_err(|problem| format!("{name}: {problem}"))?;
                        }
                    }
                    true
                }
                _ => return Err(format!("the keyword {keyword} is not supported")),
            };
            if !accepted {
                return Err(format!("{value} breaks {keyword} {rule}"));
            }
        }
        Ok(())
    }
}

fn length(value: &Value) -> Option<u64> {
    let count = value.as_str()?.chars().count();
    u64::try_from(count).ok()
}

/// The date alone: the pattern of the contract already limits the time.
fn is_calendar_date(text: &str) -> bool {
    let date = || -> Option<Date> {
        let year = text.get(0..4)?.parse().ok()?;
        let month: u8 = text.get(5..7)?.parse().ok()?;
        let day = text.get(8..10)?.parse().ok()?;
        Date::from_calendar_date(year, Month::try_from(month).ok()?, day).ok()
    };
    date().is_some()
}

fn to_json(node: &Yaml) -> Value {
    match node {
        Yaml::Value(Scalar::Null) => Value::Null,
        Yaml::Value(Scalar::Boolean(value)) => Value::Bool(*value),
        Yaml::Value(Scalar::Integer(value)) => Value::from(*value),
        Yaml::Value(Scalar::String(value)) => Value::String(value.to_string()),
        Yaml::Sequence(items) => items.iter().map(to_json).collect(),
        Yaml::Mapping(entries) => {
            let fields = entries.iter().map(|(key, value)| match to_json(key) {
                Value::String(key) => (key, to_json(value)),
                key => panic!("the key {key} is not text"),
            });
            Value::Object(fields.collect::<Map<String, Value>>())
        }
        other => panic!("this YAML is not supported: {other:?}"),
    }
}
