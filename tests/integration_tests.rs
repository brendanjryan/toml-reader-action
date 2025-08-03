use std::path::PathBuf;
use tempfile::TempDir;
use toml_reader_action::{
    github_action::{FieldSpec, GitHubAction},
    toml_reader::TomlReader,
};

fn get_test_file_path(filename: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(filename)
}

#[test]
fn test_read_simple_fields() {
    let file_path = get_test_file_path("sample.toml");
    let reader = TomlReader::new(file_path.to_str().unwrap()).unwrap();

    assert_eq!(
        reader.get_field("package.name").unwrap(),
        "my-awesome-crate"
    );
    assert_eq!(reader.get_field("package.version").unwrap(), "1.2.3");
    assert_eq!(reader.get_field("package.edition").unwrap(), "2021");
}

#[test]
fn test_read_nested_fields() {
    let file_path = get_test_file_path("nested.toml");
    let reader = TomlReader::new(file_path.to_str().unwrap()).unwrap();

    assert_eq!(reader.get_field("package.name").unwrap(), "nested-example");
    assert_eq!(
        reader.get_field("package.metadata.category").unwrap(),
        "utility"
    );
    assert_eq!(
        reader.get_field("package.metadata.docs.rs").unwrap(),
        "https://docs.rs/nested-example"
    );
    assert_eq!(
        reader
            .get_field("workspace.dependencies.shared-dep")
            .unwrap(),
        "1.0"
    );
}

#[test]
fn test_read_complex_types() {
    let file_path = get_test_file_path("complex.toml");
    let reader = TomlReader::new(file_path.to_str().unwrap()).unwrap();

    // Test numbers
    assert_eq!(reader.get_field("config.max_connections").unwrap(), "100");
    assert_eq!(reader.get_field("config.timeout_seconds").unwrap(), "30.5");

    // Test booleans
    assert_eq!(reader.get_field("config.debug_mode").unwrap(), "true");
    assert_eq!(reader.get_field("config.enable_logging").unwrap(), "false");

    // Test dates
    assert_eq!(
        reader.get_field("timestamps.created").unwrap(),
        "2023-01-15T10:30:00Z"
    );

    // Test arrays (should return JSON)
    let features = reader.get_field("features.full").unwrap();
    assert!(features.contains("async"));
    assert!(features.contains("serde/rc"));
}

#[test]
fn test_nonexistent_field() {
    let file_path = get_test_file_path("sample.toml");
    let reader = TomlReader::new(file_path.to_str().unwrap()).unwrap();

    assert!(reader.get_field("nonexistent.field").is_err());
    assert!(reader.get_field("package.nonexistent").is_err());
}

#[test]
fn test_invalid_file() {
    let result = TomlReader::new("nonexistent.toml");
    assert!(result.is_err());
}

#[test]
fn test_malformed_toml() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("malformed.toml");

    std::fs::write(&file_path, "invalid toml content [[[").unwrap();

    let result = TomlReader::new(file_path.to_str().unwrap());
    assert!(result.is_err());
}

#[test]
fn test_github_action_parse_fields_named() {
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

    match &fields[1] {
        FieldSpec::Named {
            output_name,
            toml_path,
        } => {
            assert_eq!(output_name, "name");
            assert_eq!(toml_path, "package.name");
        }
        _ => panic!("Expected Named field spec"),
    }
}

#[test]
fn test_github_action_parse_fields_auto() {
    let action = GitHubAction::new();
    let fields = action.parse_fields("package.version,dependencies.serde");

    assert_eq!(fields.len(), 2);

    match &fields[0] {
        FieldSpec::Auto { toml_path } => {
            assert_eq!(toml_path, "package.version");
        }
        _ => panic!("Expected Auto field spec"),
    }

    match &fields[1] {
        FieldSpec::Auto { toml_path } => {
            assert_eq!(toml_path, "dependencies.serde");
        }
        _ => panic!("Expected Auto field spec"),
    }
}

#[test]
fn test_github_action_parse_fields_mixed() {
    let action = GitHubAction::new();
    let fields =
        action.parse_fields("version=package.version,package.name,serde_ver=dependencies.serde");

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

    match &fields[2] {
        FieldSpec::Named {
            output_name,
            toml_path,
        } => {
            assert_eq!(output_name, "serde_ver");
            assert_eq!(toml_path, "dependencies.serde");
        }
        _ => panic!("Expected Named field spec"),
    }
}

#[test]
fn test_github_action_generate_output_name() {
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
        action.generate_output_name("features.default"),
        "features-default"
    );
    assert_eq!(
        action.generate_output_name("target.cfg(unix).dependencies.libc"),
        "target-cfg(unix)-dependencies-libc"
    );
}

#[test]
fn test_end_to_end_workflow() {
    let file_path = get_test_file_path("sample.toml");
    let reader = TomlReader::new(file_path.to_str().unwrap()).unwrap();
    let action = GitHubAction::new();

    let fields_input = "version=package.version,package.name,serde_dep=dependencies.serde";
    let field_specs = action.parse_fields(fields_input);

    assert_eq!(field_specs.len(), 3);

    // Test that we can read all the fields
    for field_spec in field_specs {
        let (output_name, toml_path) = match field_spec {
            FieldSpec::Named {
                output_name,
                toml_path,
            } => (output_name, toml_path),
            FieldSpec::Auto { toml_path } => {
                let output_name = action.generate_output_name(&toml_path);
                (output_name, toml_path)
            }
        };

        let value = reader.get_field(&toml_path).unwrap();
        assert!(!value.is_empty());

        // Validate output name format
        assert!(action.validate_output_name(&output_name).is_ok());
    }
}
