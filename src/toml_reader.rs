use anyhow::{Context, Result};
use serde_json::Value as JsonValue;
use std::fs;
use toml::Value as TomlValue;

// A basic TOML reader interface.
#[derive(Debug, Clone)]
pub struct TomlReader {
    content: TomlValue,
}

impl TomlReader {
    pub fn new(file_path: &str) -> Result<Self> {
        let content = fs::read_to_string(file_path)
            .with_context(|| format!("Failed to read TOML file: {file_path}"))?;

        let parsed: TomlValue = toml::from_str(&content)
            .with_context(|| format!("Failed to parse TOML file: {file_path}"))?;

        Ok(TomlReader { content: parsed })
    }

    pub fn get_field(&self, field_path: &str) -> Result<String> {
        let value = self
            .navigate_to_field(&self.content, field_path)
            .with_context(|| format!("Field '{field_path}' not found"))?;

        self.toml_value_to_string(value)
    }

    fn navigate_to_field<'a>(&self, value: &'a TomlValue, path: &str) -> Option<&'a TomlValue> {
        let parts: Vec<&str> = path.split('.').collect();
        let mut current = value;

        for part in parts {
            match current {
                TomlValue::Table(table) => {
                    current = table.get(part)?;
                }
                _ => return None,
            }
        }

        Some(current)
    }

    fn toml_value_to_string(&self, value: &TomlValue) -> Result<String> {
        match value {
            TomlValue::String(s) => Ok(s.clone()),
            TomlValue::Integer(i) => Ok(i.to_string()),
            TomlValue::Float(f) => Ok(f.to_string()),
            TomlValue::Boolean(b) => Ok(b.to_string()),
            TomlValue::Datetime(dt) => Ok(dt.to_string()),
            TomlValue::Array(_) | TomlValue::Table(_) => {
                let json_value = self.toml_to_json(value)?;
                serde_json::to_string(&json_value)
                    .with_context(|| "Failed to serialize complex value to JSON")
            }
        }
    }

    fn toml_to_json(&self, value: &TomlValue) -> Result<JsonValue> {
        Self::toml_to_json_static(value)
    }

    fn toml_to_json_static(value: &TomlValue) -> Result<JsonValue> {
        match value {
            TomlValue::String(s) => Ok(JsonValue::String(s.clone())),
            TomlValue::Integer(i) => Ok(JsonValue::Number(serde_json::Number::from(*i))),
            TomlValue::Float(f) => {
                let num = serde_json::Number::from_f64(*f)
                    .ok_or_else(|| anyhow::anyhow!("Invalid float value: {f}"))?;
                Ok(JsonValue::Number(num))
            }
            TomlValue::Boolean(b) => Ok(JsonValue::Bool(*b)),
            TomlValue::Datetime(dt) => Ok(JsonValue::String(dt.to_string())),
            TomlValue::Array(arr) => {
                let json_arr: Result<Vec<JsonValue>> =
                    arr.iter().map(Self::toml_to_json_static).collect();
                Ok(JsonValue::Array(json_arr?))
            }
            TomlValue::Table(table) => {
                let mut json_obj = serde_json::Map::new();
                for (key, val) in table {
                    json_obj.insert(key.clone(), Self::toml_to_json_static(val)?);
                }
                Ok(JsonValue::Object(json_obj))
            }
        }
    }
}
