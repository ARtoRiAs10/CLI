# DevKit-CLI

A multi-language developer toolkit for scaffolding, linting, and AI-assisted code help.

## Structure

```
devkit-cli/
├── python/      # Python (Typer) implementation
├── rust/        # Rust (Clap) implementation
├── go/          # Go (Cobra) implementation
└── docs/        # Shared documentation
```

## Commands (same surface across all three)

```
devkit init --framework <fw> --name <project> [--path <dir>]
devkit lint [dir]
devkit ask "<prompt>"
```

### Supported frameworks

| Key              | Stack             |
|------------------|-------------------|
| `python_fastapi` | FastAPI + Uvicorn |
| `react_app`      | React (Vite)      |
| `actix_web`      | Actix-web 4       |
| `yew_frontend`   | Yew (Wasm)        |
| `gin_api`        | Gin               |
| `svelte_app`     | SvelteKit         |

## Environment Variables

| Variable             | Purpose                             |
|----------------------|-------------------------------------|
| `OPENROUTER_API_KEY` | API key for the `ask` AI command    |
