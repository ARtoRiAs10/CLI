use std::{fs, path::Path, error::Error};
use crate::utils::render_template;

pub struct Scaffolder<'a> {
    framework: &'a str,
    name:      &'a str,
    dest:      &'a str,
}

impl<'a> Scaffolder<'a> {
    pub fn new(framework: &'a str, name: &'a str, dest: &'a str) -> Self {
        Self { framework, name, dest }
    }

    pub fn run(&self) -> Result<(), Box<dyn Error>> {
        // Templates are relative to the binary's manifest dir at build time
        let src = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("templates")
            .join(self.framework);

        if !src.is_dir() {
            return Err(format!(
                "Unknown framework: '{}'. Check rust/templates/ for available options.",
                self.framework
            ).into());
        }

        let target = Path::new(self.dest).join(self.name);
        if target.exists() {
            return Err(format!("Destination already exists: {}", target.display()).into());
        }
        fs::create_dir_all(&target)?;
        render_template(&src, &target, self.name)?;
        println!("✅ Project '{}' created at {}", self.name, target.display());
        Ok(())
    }
}
