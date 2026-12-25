# Daku v1.0.0 — Official MCP Server

Give **Antigravity**, **ChatGPT**, **Claude Desktop**, or **Cursor** complete, live knowledge of the **Daku v1.0.0** programming language (syntax, APIs, packages, `daku.config`, examples, and live native `daku run` / `daku build`).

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
1. **`daku_get_docs`** — Full Daku v1.0.0 architecture, design, and benchmarks.
2. **`daku_get_api_reference`** — Complete syntax, standard library, pure-Daku packages (`mongoose`, `cors`, `dotenv`), `daku.config`, and CLI commands.
3. **`daku_get_examples`** — List or read any working `.daku` example file.
4. **`daku_run_code`** — Compile and execute `.daku` code natively and return stdout.
5. **`daku_build_file`** — Compile a `.daku` file to a native binary or cross-target object.
