import typer
from .scaffolder import scaffold_project
from .lint import run_linter
from .ai_assistant import ask_assistant

app = typer.Typer(help="DevKit-CLI – scaffold, lint, format, AI-assist")


@app.command()
def init(
    framework: str = typer.Option(..., "--framework", "-f", help="Target framework"),
    name: str = typer.Option(..., "--name", "-n", help="Project name"),
    path: str = typer.Option(".", "--path", "-p", help="Destination folder"),
):
    """Scaffold a new project from a template."""
    scaffold_project(framework, name, path)


@app.command()
def lint(directory: str = typer.Argument(".", help="Directory to lint")):
    """Run linters & formatters (black + ruff)."""
    run_linter(directory)


@app.command()
def ask(prompt: str = typer.Argument(..., help="Question for the AI assistant")):
    """Ask the built-in AI assistant for code help."""
    answer = ask_assistant(prompt)
    typer.echo(answer)


def main() -> None:
    app()


if __name__ == "__main__":
    main()
