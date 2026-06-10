use clap::{Parser, Subcommand};
use crate::{scaffold::Scaffolder, lint::run_linter, ai::ask_assistant};

#[derive(Parser)]
#[command(name = "devkit", author, version, about = "DevKit-CLI – Rust edition")]
struct DevKit {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a new project from a template
    Init {
        #[arg(short, long, help = "Target framework")]
        framework: String,
        #[arg(short, long, help = "Project name")]
        name: String,
        #[arg(short, long, default_value = ".", help = "Destination folder")]
        path: String,
    },
    /// Run linters (cargo fmt + clippy)
    Lint {
        #[arg(default_value = ".", help = "Directory to lint")]
        dir: String,
    },
    /// Ask the AI assistant for code help
    Ask {
        prompt: String,
        #[arg(short, long, default_value = "openai/gpt-oss-120b:free", help = "OpenRouter model")]
        model: String,
    },
}

pub fn run() {
    let args = DevKit::parse();
    match args.cmd {
        Commands::Init { framework, name, path } => {
            if let Err(e) = Scaffolder::new(&framework, &name, &path).run() {
                eprintln!("❌ {e}");
                std::process::exit(1);
            }
        }
        Commands::Lint { dir } => {
            if let Err(e) = run_linter(&dir) {
                eprintln!("❌ {e}");
                std::process::exit(1);
            }
        }
        Commands::Ask { prompt, model } => {
            match ask_assistant(&prompt, &model) {
                Ok(answer) => println!("{answer}"),
                Err(e) => { eprintln!("❌ {e}"); std::process::exit(1); }
            }
        }
    }
}
