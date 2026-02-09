# {{ project-title }} Specification

This document describes the domain-specific behavior of {{ project-name }}.

## Overview

{{ server-description }}

## Tools
{% if has_tools %}
{% for tool in tools %}
### {{ tool }}

TODO: Document the {{ tool }} tool.

**Parameters:**
- TODO

**Returns:**
- TODO
{% endfor %}
{% if tools is empty %}
TODO: Document the tools exposed by this MCP server.
{% endif %}
{% else %}
This server does not expose tools.
{% endif %}
{% if has_resources %}
## Resources

TODO: Document the resources exposed by this MCP server.
{% endif %}
{% if has_prompts %}
## Prompts

TODO: Document the prompt templates exposed by this MCP server.
{% endif %}

## Configuration

| Setting | Type | Default | Description |
|---------|------|---------|-------------|
| TODO | TODO | TODO | TODO |

## Error Handling

TODO: Document error scenarios and how they are reported.
