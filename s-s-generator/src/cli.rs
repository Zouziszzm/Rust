use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "ssg",
    about = "A small static site generator",
    long_about = "ssg converts Markdown files into HTML pages using a template.\n\nQuick start:\n  ssg init my-site   # scaffold a new project\n  cd my-site\n  ssg build          # build the site into dist/\n  ssg serve          # preview on http://localhost:3000"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Build HTML from Markdown content
    Build {
        /// Input content directory
        #[arg(long, default_value = "content", value_name = "DIR")]
        input: PathBuf,

        /// Output directory for generated HTML
        #[arg(long, default_value = "dist", value_name = "DIR")]
        output: PathBuf,

        /// HTML layout template with {{placeholders}}
        #[arg(long, default_value = "templates/default.html", value_name = "FILE")]
        template: PathBuf,

        /// Build only a single file instead of the entire content directory
        #[arg(long, value_name = "FILE")]
        file: Option<PathBuf>,

        /// Static assets directory to copy into output (defaults to --input)
        #[arg(long, value_name = "DIR")]
        assets: Option<PathBuf>,

        /// Remove the output directory before building (clean build)
        #[arg(long)]
        clean: bool,
    },

    /// Scaffold a new site project with example content and a template
    Init {
        /// Directory to create the project in
        #[arg(value_name = "DIR")]
        dir: PathBuf,
    },

    /// Serve the output directory on a local HTTP port for previewing
    Serve {
        /// Directory to serve (should be the build output directory)
        #[arg(long, default_value = "dist", value_name = "DIR")]
        dir: PathBuf,

        /// Port to listen on
        #[arg(long, default_value_t = 3000, value_name = "PORT")]
        port: u16,
    },
}
