from typer.testing import CliRunner
from devkit_cli.cli import app

runner = CliRunner()


def test_init_unknown_framework():
    result = runner.invoke(app, ["init", "--framework", "unknown_fw", "--name", "myproject"])
    assert result.exit_code != 0, "Expected non-zero exit for unknown framework"
    assert "Unknown framework" in result.output


def test_lint_missing_path():
    result = runner.invoke(app, ["lint", "/does/not/exist"])
    assert result.exit_code != 0, "Expected non-zero exit for missing path"
    assert "not found" in result.output
