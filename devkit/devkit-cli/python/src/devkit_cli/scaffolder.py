import pathlib
import typer
import jinja2

# Templates live next to this package, two levels up → python/templates/
TEMPLATE_ROOT = pathlib.Path(__file__).parents[2] / "templates"


def scaffold_project(framework: str, name: str, dest: str) -> None:
    src = TEMPLATE_ROOT / framework
    if not src.is_dir():
        typer.secho(
            f"❌ Unknown framework: '{framework}'. "
            f"Available: {[d.name for d in TEMPLATE_ROOT.iterdir() if d.is_dir()]}",
            fg=typer.colors.RED,
            err=True,
        )
        raise typer.Exit(code=1)

    dest_path = pathlib.Path(dest) / name
    if dest_path.exists():
        typer.secho(
            f"❌ Destination already exists: {dest_path}", fg=typer.colors.RED, err=True
        )
        raise typer.Exit(code=1)
    dest_path.mkdir(parents=True)

    env = jinja2.Environment(loader=jinja2.FileSystemLoader(str(src)))
    for tmpl_path in sorted(src.rglob("*")):
        rel = tmpl_path.relative_to(src)
        if tmpl_path.is_dir():
            (dest_path / rel).mkdir(exist_ok=True)
            continue
        # Strip .tmpl extension from output filename
        out_rel = rel.with_suffix("") if rel.suffix == ".tmpl" else rel
        rendered = env.get_template(str(rel)).render(project_name=name)
        (dest_path / out_rel).write_text(rendered, encoding="utf-8")

    typer.secho(f"✅ Project '{name}' created at {dest_path}", fg=typer.colors.GREEN)
