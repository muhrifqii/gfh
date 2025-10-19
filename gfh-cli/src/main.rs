use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod cmd;

#[derive(Parser)]
#[command(name = "gfh")]
#[command(author, version, about = "Git from Home - Manage multiple git repositories", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Path to config file
    #[arg(short, long, global = true)]
    config: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// List all repositories
    List {
        /// Show detailed status
        #[arg(short, long)]
        status: bool,
    },

    /// Scan directories for git repositories
    Scan {
        /// Paths to scan
        paths: Vec<PathBuf>,

        /// Save found repositories to config
        #[arg(short, long)]
        save: bool,
    },

    /// Show status of all repositories
    Status {
        /// Only show repositories with changes
        #[arg(short, long)]
        dirty: bool,
    },

    /// Pull all repositories
    Pull {
        /// Repository name filter
        filter: Option<String>,
    },

    /// Push all repositories
    Push {
        /// Repository name filter
        filter: Option<String>,
    },

    /// Execute arbitrary git command across repositories
    Exec {
        /// Repository name filter
        #[arg(short, long)]
        filter: Option<String>,

        /// Git command arguments (e.g., "log -n 5")
        args: Vec<String>,
    },

    /// Add a repository to config
    Add {
        /// Repository path
        path: PathBuf,

        /// Repository name (defaults to directory name)
        #[arg(short, long)]
        name: Option<String>,

        /// Tags for the repository
        #[arg(short, long)]
        tags: Vec<String>,
    },

    /// Remove a repository from config
    Remove {
        /// Repository name
        repo: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::List { status } => cmd::list(cli.config.as_deref(), status),

        Commands::Scan { paths, save } => cmd::scan(cli.config.as_deref(), &paths, save),

        Commands::Status { dirty } => cmd::status(cli.config.as_deref(), dirty),

        Commands::Pull { filter } => cmd::pull(cli.config.as_deref(), filter.as_deref()),

        Commands::Push { filter } => cmd::push(cli.config.as_deref(), filter.as_deref()),

        Commands::Exec { filter, args } => {
            cmd::execute(cli.config.as_deref(), filter.as_deref(), &args)
        }

        Commands::Add { path, name, tags } => cmd::add(cli.config.as_deref(), path, name, tags),

        Commands::Remove { repo } => cmd::remove(cli.config.as_deref(), &repo),
    }
}
