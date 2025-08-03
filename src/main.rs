use anyhow::Result;
use std::env;

mod github_action;
mod toml_reader;

use github_action::GitHubAction;
use toml_reader::TomlReader;

fn main() -> Result<()> {
    let file_path = env::var("INPUT_FILE")
        .map_err(|_| anyhow::anyhow!("INPUT_FILE environment variable is required"))?;

    let fields_input = env::var("INPUT_FIELDS")
        .map_err(|_| anyhow::anyhow!("INPUT_FIELDS environment variable is required"))?;

    let reader = TomlReader::new(&file_path)?;
    let action = GitHubAction::new();

    let field_specs = action.parse_fields(&fields_input);

    for field_spec in field_specs {
        let (output_name, toml_path) = match field_spec {
            github_action::FieldSpec::Named {
                output_name,
                toml_path,
            } => (output_name, toml_path),
            github_action::FieldSpec::Auto { toml_path } => {
                let output_name = action.generate_output_name(&toml_path);
                (output_name, toml_path)
            }
        };

        match reader.get_field(&toml_path) {
            Ok(value) => {
                action.set_output(&output_name, &value)?;
                eprintln!("Set output '{output_name}' = '{value}'");
            }
            Err(e) => {
                eprintln!("Failed to read field '{toml_path}': {e}");
                std::process::exit(1);
            }
        }
    }

    Ok(())
}
