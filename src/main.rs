mod commands;
mod config;
mod db;
mod types;
mod ui;
mod utils;

use clap::{Parser, Subcommand};
use config::db::{get_turso_token, get_turso_url};
use db::{ZUKO_DATABASE, ZUKO_DB};
use libsql::Builder;
use std::fs::create_dir_all;

use crate::config::zuko_context::ZukoContext;

#[derive(Parser)]
#[command(name = "zuko")]
#[command(
    about = "CLI to upgrade your DSA practice",
    long_about = "Zuko is a blazing-fast, is a terminal-first CLI tool to supercharge your daily Data Structures and Algorithms (DSA) practice. It helps you stay consistent with your Data Structures & Algorithms (DSA) practice. With powerful UI, fast fuzzy search, and automatic boilerplate generation, Zuko brings discipline and speed to your daily routine."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize zuko in the current directory
    Init,

    /// List questions optionally filtered by topic, difficulty, or solved status
    List {
        #[arg(long)]
        topic_slug: Option<String>,

        #[arg(long)]
        difficulty: Option<String>,

        #[arg(long, default_value_t = false)]
        solved: bool,
    },

    /// Sync with the remote zuko database
    Sync,

    /// Scaffold a solution for a specific question
    Solve {
        /// The title slug of the question
        slug: String,
    },
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let cli = Cli::parse();

    let mut context = ZukoContext::load_or_default();
    if command_needs_zuko_db(&cli.command) {
        if let Err(e) = setup_zuko_db(&context).await {
            eprintln!("Failed to initialize zuko database: {}", e);
            return;
        }
    }

    match &cli.command {
        Commands::Init => {
            // Handle the init command
            if let Err(e) = commands::init::execute(&mut context).await {
                eprintln!("Initialization failed: {}", e);
            }
        }
        Commands::List {
            topic_slug,
            difficulty,
            solved,
        } => {
            // Handle the list command
            commands::list::execute(&context, topic_slug.clone(), difficulty.clone(), *solved)
                .await;
        }
        Commands::Sync => {
            // Handle the sync command
            commands::sync::execute().await;
        }
        Commands::Solve { slug } => {
            // Handle the solve command
            commands::solve::execute(&context, slug.clone()).await;
        }
    }
}

fn command_needs_zuko_db(command: &Commands) -> bool {
    !matches!(command, Commands::Init)
}

async fn setup_zuko_db(context: &ZukoContext) -> Result<(), String> {
    let db_dir = context.cli_dir.join("db");
    if !db_dir.exists() {
        create_dir_all(&db_dir)
            .map_err(|e| format!("Failed to create directory {}: {}", db_dir.display(), e))?;
    }

    // initialize zuko db (creates local replica if missing, syncs if it already exists)
    let zuko_db = Builder::new_remote_replica(
        format!("{}", context.cli_dir.join("db/zuko.db").display()).to_string(),
        get_turso_url(), //remote DB connection string
        get_turso_token().map_err(|_| "ZUKO_DB_TOKEN must be set".to_string())?, //remote DB encryption string
    )
    .build()
    .await
    .map_err(|e| format!("Failed to build connection to zuko-cli.db: {}", e))?;

    let zuko_db_connection = zuko_db
        .connect()
        .map_err(|e| format!("Failed to connect to zuko-cli.db: {}", e))?;

    ZUKO_DATABASE
        .set(zuko_db)
        .map_err(|_| "ZUKO_DATABASE already initialized!".to_string())?;

    ZUKO_DB
        .set(zuko_db_connection)
        .map_err(|_| "ZUKO_DB already initialized!".to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Commands, command_needs_zuko_db};

    #[test]
    fn init_does_not_need_zuko_db() {
        assert!(!command_needs_zuko_db(&Commands::Init));
    }

    #[test]
    fn data_commands_need_zuko_db() {
        assert!(command_needs_zuko_db(&Commands::List {
            topic_slug: None,
            difficulty: None,
            solved: false,
        }));
        assert!(command_needs_zuko_db(&Commands::Sync));
        assert!(command_needs_zuko_db(&Commands::Solve {
            slug: "two-sum".to_string(),
        }));
    }
}
