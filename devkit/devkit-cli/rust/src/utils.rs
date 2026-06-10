use std::{fs, path::{Path, PathBuf}, error::Error};
use tera::{Context, Tera};
use walkdir::WalkDir;

pub fn render_template(src: &Path, dst: &Path, project_name: &str) -> Result<(), Box<dyn Error>> {
    let mut tera = Tera::default();

    // Collect all *.tmpl files and register them
    let tmpl_files: Vec<(PathBuf, Option<&str>)> = WalkDir::new(src)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|s| s == "tmpl").unwrap_or(false))
        .map(|e| (e.path().to_path_buf(), None))
        .collect();

    if !tmpl_files.is_empty() {
        tera.add_template_files(tmpl_files)?;
    }

    let mut ctx = Context::new();
    ctx.insert("project_name", project_name);

    for entry in WalkDir::new(src) {
        let entry = entry?;
        let rel = entry.path().strip_prefix(src)?;
        let out_path = dst.join(rel);

        if entry.file_type().is_dir() {
            fs::create_dir_all(&out_path)?;
            continue;
        }

        if entry.path().extension().map(|s| s == "tmpl").unwrap_or(false) {
            let template_key = rel.to_str().ok_or("Non-UTF-8 path")?;
            let rendered = tera.render(template_key, &ctx)?;
            // Remove the .tmpl suffix from the output file
            let target = out_path.with_extension("");
            fs::write(target, rendered)?;
        } else {
            fs::copy(entry.path(), out_path)?;
        }
    }
    Ok(())
}
