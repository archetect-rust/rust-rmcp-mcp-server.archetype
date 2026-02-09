# {{ project-title }}

{{ server-description }}

## Installation

### From Source

```bash
cargo install --path crates/{{ project-name }}-bin
```
{% if has_configure_tui %}
### Register with Claude Desktop

```bash
{{ project-name }} configure
```

Or manually add to `~/.claude.json`:

```json
{
  "mcpServers": {
    "{{ project-name }}": {
      "command": "{{ project-name }}",
      "args": ["stdio"]
    }
  }
}
```
{% else %}
### Claude Desktop Configuration

Add to `~/.claude.json`:

```json
{
  "mcpServers": {
    "{{ project-name }}": {
      "command": "{{ project-name }}",
      "args": ["stdio"]
    }
  }
}
```
{% endif %}

## Usage

### List Available Tools

```bash
{{ project-name }} tools
```

### Test Tool Implementations

```bash
{{ project-name }} test
```
{% if has_stdio %}
### Run in Stdio Mode

```bash
{{ project-name }} stdio
```
{% endif %}
{% if has_http %}
### Run as HTTP Server

```bash
{{ project-name }} serve --port 3000
```
{% endif %}

## Configuration

Configuration files are loaded in order (later overrides earlier):

1. `~/.config/{{ project-name }}/config.toml` (user defaults)
2. `.mcp/{{ project-name }}/config.toml` (project settings)
3. `.mcp/{{ project-name }}/config.local.toml` (local overrides, gitignored)
4. Environment variables (`{{ PROJECT_NAME }}_*`)
5. CLI arguments

See `.mcp/{{ project-name }}/config.toml.example` for available options.

## Development
{% if has_xtask %}
### Using xtask

```bash
cargo xtask build          # Build release binary
cargo xtask install        # Install to ~/.cargo/bin
cargo xtask test           # Run all tests
cargo xtask run stdio      # Run the server
```
{% else %}
### Build

```bash
cargo build --release
```

### Test

```bash
cargo test
```
{% endif %}

## License

MIT
