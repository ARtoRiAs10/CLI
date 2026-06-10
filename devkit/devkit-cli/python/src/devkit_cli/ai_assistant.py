import os
import httpx
import typer

OPENROUTER_API_URL = "https://openrouter.ai/api/v1/chat/completions"
DEFAULT_MODEL = "openai/gpt-oss-120b:free"  # update to any OpenRouter model you prefer


def ask_assistant(prompt: str, model: str = DEFAULT_MODEL) -> str:
    api_key = os.getenv("OPENROUTER_API_KEY")
    if not api_key:
        typer.secho(
            "⚠️  OPENROUTER_API_KEY is not set.", fg=typer.colors.YELLOW, err=True
        )
        raise typer.Exit(code=1)

    headers = {
        "Authorization": f"Bearer {api_key}",
        "Content-Type": "application/json",
        "HTTP-Referer": "https://github.com/yourorg/devkit-cli",
    }
    payload = {
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
    }
    try:
        resp = httpx.post(
            OPENROUTER_API_URL, json=payload, headers=headers, timeout=60.0
        )
        resp.raise_for_status()
    except httpx.HTTPStatusError as exc:
        typer.secho(
            f"❌ API error {exc.response.status_code}: {exc.response.text}",
            fg=typer.colors.RED,
            err=True,
        )
        raise typer.Exit(code=1) from exc
    return resp.json()["choices"][0]["message"]["content"]
