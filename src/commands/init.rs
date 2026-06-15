use crate::config::zuko_context::ZukoContext;
use crate::types::{Difficulty, DifficultyFilter};
use anyhow::{Context, Result};
use inquire::{Confirm, MultiSelect, Select, Text};
use std::fs::create_dir_all;

/// Interactive setup wizard. Prompts user for preferences and saves config.
pub async fn execute(context: &mut ZukoContext) -> Result<()> {
    /*
    TODO: sync remote zuko DB
    */

    let username = Text::new("👤 Your name?")
        .prompt()
        .context("Failed to prompt for username")?;

    let project_name = Text::new("🗂️  Project name?")
        .prompt()
        .context("Failed to prompt for project name")?;

    let git_init = Confirm::new("🌀 Initialize Git?")
        .with_default(context.init_git)
        .prompt()
        .context("Failed to prompt for git init")?;

    let track_progress = Confirm::new("📈 Track progress?")
        .with_default(context.track_progress)
        .prompt()
        .context("Failed to prompt for track progress")?;

    let editor = Text::new("📝 Editor of choice?")
        .with_default("code")
        .prompt()
        .context("Failed to prompt for editor")?;

    let preferred_language = MultiSelect::new(
        "🧠 Preferred language?",
        context.preferred_language_list.clone(),
    )
    .prompt()
    .context("Failed to prompt for preferred language")?;

    let options = vec![
        DifficultyFilter::All,
        DifficultyFilter::Specific(Difficulty::Easy),
        DifficultyFilter::Specific(Difficulty::Medium),
        DifficultyFilter::Specific(Difficulty::Hard),
    ];

    let difficulty_mode = Select::new("🎚️ Default difficulty?", options)
        .prompt()
        .context("Failed to prompt for difficulty mode")?;

    let project_root = std::env::current_dir()
        .context("Failed to get current directory")?
        .join(&project_name);
    create_dir_all(&project_root).context("Failed to create project directory")?;

    // Update the context with the gathered information
    context.project_name = project_name;
    context.username = username;
    context.init_git = git_init;
    context.track_progress = track_progress;
    context.editor_cmd = editor;
    context.preferred_language_list = preferred_language;
    context.difficulty = difficulty_mode;
    context.project_root = project_root;

    context
        .save_to_file()
        .context("Failed to save config to file")?;

    // if track_progress {
    // TODO
    // connect_to_zuko_user_db(
    //     format!("file://{}", context.project_root.join("/db/zuko_user.db").display())
    // ).await.expect("Failed to connect to zuko_user.db");

    // }

    println!("Zuko initialized successfully!");
    Ok(())
}
