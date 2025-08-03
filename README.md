# TOML Reader GitHub Action

A fast, Rust-based GitHub Action to read multiple fields from TOML files with named outputs.

## Inputs

| Input | Description | Required |
|-------|-------------|----------|
| `file` | The TOML file to read from | ✅ |
| `fields` | Comma-separated list of fields with optional output names | ✅ |

## Outputs

Dynamic outputs are created based on your `fields` input:
- **Named**: `version=package.version` creates output `version`
- **Auto-generated**: `package.version` creates output `package-version`

## Usage Examples

### Basic Usage with Named Outputs

```yaml
- name: Read TOML values
  uses: brendanjryan/toml-reader@v1.0.0
  id: toml
  with:
    file: 'Cargo.toml'
    fields: 'version=package.version,name=package.name,edition=package.edition'

- name: Use the values
  run: |
    echo "Package: ${{ steps.toml.outputs.name }}"
    echo "Version: ${{ steps.toml.outputs.version }}"
    echo "Edition: ${{ steps.toml.outputs.edition }}"
```

### Auto-generated Output Names

```yaml
- name: Read TOML values
  uses: brendanjryan/toml-reader@v1.0.0
  id: toml
  with:
    file: 'Cargo.toml'
    fields: 'package.version,package.name,dependencies.serde'

- name: Use the values
  run: |
    echo "Version: ${{ steps.toml.outputs.package-version }}"
    echo "Name: ${{ steps.toml.outputs.package-name }}"
    echo "Serde: ${{ steps.toml.outputs.dependencies-serde }}"
```

### Mixed Approach

```yaml
- name: Read TOML values
  uses: brendanjryan/toml-reader@v1.0.0
  id: toml
  with:
    file: 'pyproject.toml'
    fields: 'version=project.version,project.name,deps=project.dependencies'

- name: Use the values
  run: |
    echo "Project: ${{ steps.toml.outputs.project-name }}"
    echo "Version: ${{ steps.toml.outputs.version }}"
    echo "Dependencies: ${{ steps.toml.outputs.deps }}"
```

### Reading Complex Values

The action can handle arrays and objects by converting them to JSON:

```yaml
- name: Read complex TOML
  uses: brendanjryan/toml-reader@v1.0.0
  id: toml
  with:
    file: 'Cargo.toml'
    fields: 'features=features.default,keywords=package.keywords'

- name: Parse JSON outputs
  run: |
    echo "Default features: ${{ steps.toml.outputs.features }}"
    echo "Keywords: ${{ steps.toml.outputs.keywords }}"
```

## Field Path Syntax

Use dot notation to access nested fields:

```toml
[package]
name = "my-crate"
version = "1.0.0"

[package.metadata]
category = "utility"

[dependencies]
serde = "1.0"
tokio = { version = "1.0", features = ["full"] }
```

Field paths:
- `package.name` → `"my-crate"`
- `package.version` → `"1.0.0"`
- `package.metadata.category` → `"utility"`
- `dependencies.serde` → `"1.0"`
- `dependencies.tokio` → `{"version":"1.0","features":["full"]}`

## Output Name Generation

When using auto-generated names, field paths are converted as follows:
- Replace `.` with `-`
- Replace `_` with `-`
- Convert to lowercase
- Remove array brackets

Examples:
- `package.version` → `package-version`
- `build_dependencies.cc` → `build-dependencies-cc`
- `features.default` → `features-default`


## License

MIT
