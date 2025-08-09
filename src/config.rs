use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;
use dialoguer::{theme::ColorfulTheme, Input, Password, Confirm};
use colored::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub github_token: String,
    pub anthropic_api_key: String,
    pub default_output_dir: PathBuf,
    pub rate_limit_delay: u64,
    pub max_concurrent_requests: usize,
    pub template_style: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            github_token: String::new(),
            anthropic_api_key: String::new(),
            default_output_dir: PathBuf::from("./generated"),
            rate_limit_delay: 1000, // 1 second
            max_concurrent_requests: 5,
            template_style: "comprehensive".to_string(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        // Try to load from config file first
        if let Ok(config) = Self::load_from_file() {
            return Ok(config);
        }

        // Fall back to environment variables
        Self::load_from_env()
    }

    pub fn load_from_file() -> Result<Self> {
        let config_path = Self::config_path()?;
        
        if !config_path.exists() {
            return Err(anyhow!("Configuration file not found"));
        }

        let content = fs::read_to_string(&config_path)
            .context("Failed to read configuration file")?;
        
        let config: Config = toml::from_str(&content)
            .context("Failed to parse configuration file")?;

        Ok(config)
    }

    pub fn load_from_env() -> Result<Self> {
        let github_token = std::env::var("GITHUB_TOKEN")
            .context("GITHUB_TOKEN environment variable not set")?;
        
        let anthropic_api_key = std::env::var("ANTHROPIC_API_KEY")
            .context("ANTHROPIC_API_KEY environment variable not set")?;

        Ok(Config {
            github_token,
            anthropic_api_key,
            ..Default::default()
        })
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;
        
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .context("Failed to create config directory")?;
        }

        let content = toml::to_string_pretty(self)
            .context("Failed to serialize configuration")?;

        fs::write(&config_path, content)
            .context("Failed to write configuration file")?;

        println!("{} Configuration saved to: {}", "✓".green(), config_path.display());
        Ok(())
    }

    pub async fn init_interactive() -> Result<Self> {
        println!("{}", "Configuration Setup".cyan().bold());
        println!("Let's configure your GitHub README Generator.\n");

        // GitHub Token
        println!("{}", "Step 1: GitHub Personal Access Token".yellow().bold());
        println!("You need a GitHub Personal Access Token with 'repo' or 'public_repo' scope.");
        println!("Get one at: https://github.com/settings/tokens\n");

        let github_token: String = Password::with_theme(&ColorfulTheme::default())
            .with_prompt("GitHub Token")
            .interact()?;

        // Anthropic API Key
        println!("\n{}", "Step 2: Anthropic API Key".yellow().bold());
        println!("You need an Anthropic API key for Claude AI.");
        println!("Get one at: https://console.anthropic.com/\n");

        let anthropic_api_key: String = Password::with_theme(&ColorfulTheme::default())
            .with_prompt("Anthropic API Key")
            .interact()?;

        // Output directory
        println!("\n{}", "Step 3: Default Output Directory".yellow().bold());
        let output_dir: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Default output directory")
            .default("./generated".to_string())
            .interact()?;

        // Rate limiting
        println!("\n{}", "Step 4: Rate Limiting".yellow().bold());
        let rate_limit_delay: u64 = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Delay between requests (milliseconds)")
            .default(1000)
            .interact()?;

        let max_concurrent: usize = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Maximum concurrent requests")
            .default(5)
            .interact()?;

        // Template style
        println!("\n{}", "Step 5: README Template Style".yellow().bold());
        let template_options = vec!["comprehensive", "minimal", "technical", "creative"];
        let template_style: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Template style")
            .default("comprehensive".to_string())
            .interact()?;

        let config = Config {
            github_token,
            anthropic_api_key,
            default_output_dir: PathBuf::from(output_dir),
            rate_limit_delay,
            max_concurrent_requests: max_concurrent,
            template_style,
        };

        // Ask to save
        let save_config = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Save this configuration?")
            .default(true)
            .interact()?;

        if save_config {
            config.save()?;
        }

        Ok(config)
    }

    fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
            .context("Could not determine config directory")?;

        Ok(config_dir.join("github-readme-generator").join("config.toml"))
    }

    pub fn validate(&self) -> Result<()> {
        if self.github_token.is_empty() {
            return Err(anyhow!("GitHub token is required"));
        }

        if self.anthropic_api_key.is_empty() {
            return Err(anyhow!("Anthropic API key is required"));
        }

        if self.rate_limit_delay < 100 {
            return Err(anyhow!("Rate limit delay should be at least 100ms"));
        }

        if self.max_concurrent_requests == 0 {
            return Err(anyhow!("Max concurrent requests must be greater than 0"));
        }

        Ok(())
    }
}