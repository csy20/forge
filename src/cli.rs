use crate::commands::{docker, docs, lint, list, new, test};
use clap::{Parser, Subcommand};
use std::error::Error;

#[derive(Parser)]
#[command(name = "forge")]
#[command(version = "0.1.0")]
#[command(about = "Scaffold opinionated project templates with Docker, linting, testing, and CI/CD pre-configured", long_about = None)]
pub struct ForgeCli {
    #[command(subcommand)]
    pub command: ForgeCommand,
}

#[derive(Subcommand)]
pub enum ForgeCommand {
    /// Scaffold a new project
    New {
        /// Name of the project to create
        name: String,

        /// Template to use (node-express, react-vite, rust-lib, fullstack)
        #[arg(short, long, default_value = "node-express")]
        template: String,
    },

    /// List available templates
    List,

    /// Run linter for current project
    Lint,

    /// Run test suite
    Test,

    /// Docker commands
    Docker {
        #[command(subcommand)]
        action: DockerAction,
    },

    /// Regenerate README.md
    Docs,
}

#[derive(Subcommand)]
pub enum DockerAction {
    /// Build Docker image
    Build,
    /// Start Docker Compose stack
    Up,
}

impl ForgeCli {
    pub fn run(&self) -> Result<(), Box<dyn Error>> {
        match &self.command {
            ForgeCommand::New { name, template } => new::handle_new(name, template),
            ForgeCommand::List => list::handle_list(),
            ForgeCommand::Lint => lint::handle_lint(),
            ForgeCommand::Test => test::handle_test(),
            ForgeCommand::Docker { action } => docker::handle_docker(action),
            ForgeCommand::Docs => docs::handle_docs(),
        }
    }
}
