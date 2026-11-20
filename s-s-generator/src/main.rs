use std::time::Instant;

use anyhow::Result;
use clap::Parser;

mod cli;

use cli::{Cli, Command};
use ssg::color::Paint;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Build {
            input,
            output,
            template,
            file,
            assets,
            clean,
        } => {
            if clean && output.exists() {
                eprintln!("{} {}", "Cleaning".yellow().bold(), output.display());
                std::fs::remove_dir_all(&output)?;
            }

            let assets_dir = assets.unwrap_or_else(|| input.clone());

            if let Some(path) = file {
                let raw = ssg::read_file(&path)?;
                eprintln!(
                    "{} {} ({} bytes)",
                    "Read".green().bold(),
                    path.display(),
                    raw.len()
                );
            } else {
                eprintln!(
                    "{} {} \u{2192} {}",
                    "Building".green().bold(),
                    input.display(),
                    output.display()
                );

                let t0 = Instant::now();
                let count = ssg::build_site(&input, &output, &template, &assets_dir)?;
                let elapsed = t0.elapsed();

                eprintln!(
                    "\n{} {} page(s) in {:.2}s  \u{2192}  {}",
                    "Done!".green().bold(),
                    count,
                    elapsed.as_secs_f64(),
                    output.display().to_string().green(),
                );
            }
        }

        Command::Init { dir } => {
            eprintln!("{} {}", "Scaffolding".green().bold(), dir.display());
            ssg::init_project(&dir)?;
            eprintln!(
                "\n{} Project ready. Next steps:\n\n  cd {}\n  ssg build\n  ssg serve",
                "Done!".green().bold(),
                dir.display()
            );
        }

        Command::Serve { dir, port } => {
            if !dir.exists() {
                eprintln!(
                    "{} '{}' does not exist \u{2014} run `ssg build` first",
                    "Error:".red().bold(),
                    dir.display()
                );
                std::process::exit(1);
            }
            ssg::serve(&dir, port)?;
        }
    }

    Ok(())
}
