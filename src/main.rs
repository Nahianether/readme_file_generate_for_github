use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use std::path::PathBuf;
use tracing::{error, info, warn};

mod api;
mod config;
mod generator;
mod models;
mod templates;
mod utils;

use crate::config::Config;
use crate::generator::ReadmeGenerator;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(name = "github-readme-gen")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate README for a specific repository
    Single {
        /// GitHub username
        #[arg(short, long)]
        username: String,
        /// Repository name
        #[arg(short, long)]
        repo: String,
        /// Output directory
        #[arg(short, long, default_value = "./generated")]
        output: PathBuf,
    },
    /// Generate READMEs for all user repositories
    Batch {
        /// GitHub username
        #[arg(short, long)]
        username: String,
        /// Maximum number of repositories to process
        #[arg(short, long)]
        limit: Option<usize>,
        /// Output directory
        #[arg(short, long, default_value = "./generated")]
        output: PathBuf,
        /// Skip repositories that already have a README
        #[arg(long)]
        skip_existing: bool,
    },
    /// Interactive mode
    Interactive,
    /// Initialize configuration
    Init,
    /// List user repositories
    List {
        /// GitHub username
        #[arg(short, long)]
        username: String,
        /// Show only repositories without README
        #[arg(long)]
        no_readme: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Load environment variables
    dotenv::dotenv().ok();

    let cli = Cli::parse();

    match cli.command {
        Commands::Single {
            username,
            repo,
            output,
        } => {
            let config = Config::load().context("Failed to load configuration")?;
            let generator = ReadmeGenerator::new(config)?;

            info!("Generating README for {}/{}", username, repo);
            generator.generate_single(&username, &repo, &output).await?;

            println!("{} README generated successfully!", "✓".green());
        }

        Commands::Batch {
            username,
            limit,
            output,
            skip_existing,
        } => {
            let config = Config::load().context("Failed to load configuration")?;
            let generator = ReadmeGenerator::new(config)?;

            info!("Generating READMEs for user: {}", username);
            let results = generator
                .generate_batch(&username, limit, &output, skip_existing)
                .await?;

            println!("{} Generated {} README files", "✓".green(), results.len());
        }

        Commands::Interactive => {
            run_interactive_mode().await?;
        }

        Commands::Init => {
            Config::init_interactive().await?;
            println!("{} Configuration initialized!", "✓".green());
        }

        Commands::List {
            username,
            no_readme,
        } => {
            let config = Config::load().context("Failed to load configuration")?;
            let generator = ReadmeGenerator::new(config)?;

            generator.list_repositories(&username, no_readme).await?;
        }
    }

    Ok(())
}

async fn run_interactive_mode() -> Result<()> {
    use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};

    println!(
        "{}",
        "GitHub README Generator - Interactive Mode".cyan().bold()
    );
    println!();

    // Load or create config
    let config = match Config::load() {
        Ok(config) => {
            println!("{} Configuration loaded", "✓".green());
            config
        }
        Err(_) => {
            println!("{} No configuration found. Let's set it up!", "!".yellow());
            Config::init_interactive().await?
        }
    };

    let generator = ReadmeGenerator::new(config)?;

    // Get username
    let username: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("GitHub username")
        .interact_text()?;

    // Choose action
    let actions = vec![
        "Generate for specific repository",
        "Generate for all repositories",
        "List repositories",
        "Exit",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("What would you like to do?")
        .default(0)
        .items(&actions)
        .interact()?;

    match selection {
        0 => {
            let repo: String = Input::with_theme(&ColorfulTheme::default())
                .with_prompt("Repository name")
                .interact_text()?;

            let output = PathBuf::from("./generated");
            generator.generate_single(&username, &repo, &output).await?;
            println!("{} README generated!", "✓".green());
        }

        1 => {
            let limit: Option<usize> = Input::with_theme(&ColorfulTheme::default())
                .with_prompt("Maximum repositories to process (leave empty for all)")
                .allow_empty(true)
                .interact_text()
                .ok();

            let skip_existing = Confirm::with_theme(&ColorfulTheme::default())
                .with_prompt("Skip repositories that already have a README?")
                .default(true)
                .interact()?;

            let output = PathBuf::from("./generated");
            let results = generator
                .generate_batch(&username, limit, &output, skip_existing)
                .await?;
            println!("{} Generated {} README files", "✓".green(), results.len());
        }

        2 => {
            let no_readme = Confirm::with_theme(&ColorfulTheme::default())
                .with_prompt("Show only repositories without README?")
                .default(false)
                .interact()?;

            generator.list_repositories(&username, no_readme).await?;
        }

        3 => {
            println!("Goodbye!");
            return Ok(());
        }

        _ => unreachable!(),
    }

    Ok(())
}
