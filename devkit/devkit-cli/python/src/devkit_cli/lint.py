import subprocess
import pathlib
import typer


def run_linter(target: str) -> None:
    path = pathlib.Path(target)
    if not path.exists():
        typer.secho(f"❌ Path not found: {target}", fg=typer.colors.RED, err=True)
        raise typer.Exit(code=1)
    typer.echo(f"🔍 Formatting with black: {path}")
    subprocess.run(["black", str(path)], check=False)
    typer.echo(f"🔍 Linting with ruff: {path}")
    subprocess.run(["ruff", "check", str(path)], check=False)
    typer.secho("🔧 Linting & formatting complete.", fg=typer.colors.GREEN)
