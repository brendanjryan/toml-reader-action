use anyhow::{Context, Result};
use std::env;
use std::fs::OpenOptions;
use std::io::Write;

#[derive(Debug, Clone)]
pub enum FieldSpec {
    Named {
        output_name: String,
        toml_path: String,
    },
    Auto {
        toml_path: String,
    },
}

pub struct GitHubAction;

impl GitHubAction {
    pub fn new() -> Self {
        GitHubAction
    }

    pub fn parse_fields(&self, fields_input: &str) -> Vec<FieldSpec> {
        fields_input
            .split(',')
            .map(|field| {
                let field = field.trim();
                if let Some((name, path)) = field.split_once('=') {
                    FieldSpec::Named {
                        output_name: name.trim().to_string(),
                        toml_path: path.trim().to_string(),
                    }
                } else {
                    FieldSpec::Auto {
                        toml_path: field.to_string(),
                    }
                }
            })
            .collect()
    }

    pub fn generate_output_name(&self, toml_path: &str) -> String {
        toml_path
            .replace(['.', '_', '['], "-")
            .replace(']', "")
            .to_lowercase()
    }

    pub fn set_output(&self, name: &str, value: &str) -> Result<()> {
        self.validate_output_name(name)?;

        if let Ok(github_output_path) = env::var("GITHUB_OUTPUT") {
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&github_output_path)
                .with_context(|| {
                    format!("Failed to open GITHUB_OUTPUT file: {github_output_path}")
                })?;

            if value.contains('\n') || value.contains('\r') {
                let delimiter = self.generate_delimiter();
                writeln!(file, "{name}<<{delimiter}")?;
                writeln!(file, "{value}")?;
                writeln!(file, "{delimiter}")?;
            } else {
                writeln!(file, "{name}={value}")?;
            }
        }

        Ok(())
    }

    pub fn validate_output_name(&self, name: &str) -> Result<()> {
        if name.is_empty() {
            return Err(anyhow::anyhow!("Output name cannot be empty"));
        }

        if !name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        {
            return Err(anyhow::anyhow!(
                "Output name '{}' contains invalid characters. Only alphanumeric, '-', and '_' are allowed",
                name
            ));
        }

        Ok(())
    }

    fn generate_delimiter(&self) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        format!("EOF_{timestamp}")
    }
}

impl Default for GitHubAction {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_fields_named() {
        let action = GitHubAction::new();
        let fields = action.parse_fields("version=package.version,name=package.name");

        assert_eq!(fields.len(), 2);
        match &fields[0] {
            FieldSpec::Named {
                output_name,
                toml_path,
            } => {
                assert_eq!(output_name, "version");
                assert_eq!(toml_path, "package.version");
            }
            _ => panic!("Expected Named field spec"),
        }
    }

    #[test]
    fn test_parse_fields_auto() {
        let action = GitHubAction::new();
        let fields = action.parse_fields("package.version,dependencies.serde");

        assert_eq!(fields.len(), 2);
        match &fields[0] {
            FieldSpec::Auto { toml_path } => {
                assert_eq!(toml_path, "package.version");
            }
            _ => panic!("Expected Auto field spec"),
        }
    }

    #[test]
    fn test_parse_fields_mixed() {
        let action = GitHubAction::new();
        let fields = action
            .parse_fields("version=package.version,package.name,serde_ver=dependencies.serde");

        assert_eq!(fields.len(), 3);

        match &fields[0] {
            FieldSpec::Named {
                output_name,
                toml_path,
            } => {
                assert_eq!(output_name, "version");
                assert_eq!(toml_path, "package.version");
            }
            _ => panic!("Expected Named field spec"),
        }

        match &fields[1] {
            FieldSpec::Auto { toml_path } => {
                assert_eq!(toml_path, "package.name");
            }
            _ => panic!("Expected Auto field spec"),
        }
    }

    #[test]
    fn test_generate_output_name() {
        let action = GitHubAction::new();

        assert_eq!(
            action.generate_output_name("package.version"),
            "package-version"
        );
        assert_eq!(
            action.generate_output_name("build_dependencies.cc"),
            "build-dependencies-cc"
        );
        assert_eq!(
            action.generate_output_name("array[0].field"),
            "array-0-field"
        );
    }

    #[test]
    fn test_validate_output_name() {
        let action = GitHubAction::new();

        assert!(action.validate_output_name("valid-name").is_ok());
        assert!(action.validate_output_name("valid_name").is_ok());
        assert!(action.validate_output_name("validname123").is_ok());

        assert!(action.validate_output_name("").is_err());
        assert!(action.validate_output_name("invalid.name").is_err());
        assert!(action.validate_output_name("invalid name").is_err());
        assert!(action.validate_output_name("invalid@name").is_err());
    }
}
