# Daku Backend Language MCP Server (experimental)

Give **Antigravity**, **ChatGPT**, **Claude Desktop**, or **Cursor** documentation and tools for **Daku**, an experimental Rust-based native backend language with JavaScript/TypeScript-inspired syntax. Daku is not a frontend or browser language and has no DOM runtime. The reference covers its current syntax subset, backend APIs, `daku.config`, examples, and native `daku run` / `daku build` tools.

## Plug-and-Play MCP Config (`mcp_config.json`)

Add this entry to your MCP settings in Antigravity, Claude Desktop, or Cursor:

```json
{
  "mcpServers": {
    "daku": {
      "command": "node",
      "args": ["e:/Projects/Daku/daku-mcp/server.mjs"]
    }
  }
}
```

## Available MCP Tools
1. **`daku_get_docs`** — Daku backend language architecture, current design, and benchmark context.
2. **`daku_get_api_reference`** — Current syntax subset, backend runtime APIs, `daku.config`, and CLI commands.
3. **`daku_get_examples`** — List or read any working `.daku` example file.
4. **`daku_run_code`** — Compile and execute `.daku` code natively and return stdout.
5. **`daku_build_file`** — Compile a `.daku` file to a native binary or cross-target object.
