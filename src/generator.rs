use anyhow::{Context, Result, anyhow};
use std::path::{Path, PathBuf};
use std::fs;
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::sleep;
use indicatif::{ProgressBar, ProgressStyle};
use colored::*;
use tracing::{info, warn, error, debug};

use crate::api::{GitHubApi, AnthropicApi};
use crate::config::Config;
use crate::models::*;
use crate::utils::FileAnalyzer;

pub struct ReadmeGenerator {
    github_api: GitHubApi,
    anthropic_api: AnthropicApi,
    config: Config,
}

impl ReadmeGenerator {
    pub fn new(config: Config) -> Result<Self> {
        config.validate().context("Invalid configuration")?;

        let github_api = GitHubApi::new(
            config.github_token.clone(),
            Duration::from_millis(config.rate_limit_delay),
        )?;

        let anthropic_api = AnthropicApi::new(config.anthropic_api_key.clone())?;

        Ok(Self {
            github_api,
            anthropic_api,
            config,
        })
    }

    pub async fn generate_single(
        &self,
        username: &str,
        repo_name: &str,
        output_dir: &Path,
    ) -> Result<GenerationResult> {
        info!("Generating README for {}/{}", username, repo_name);

        // Create output directory
        fs::create_dir_all(output_dir)
            .context("Failed to create output directory")?;

        // Analyze repository
        let analysis = self.analyze_repository(username, repo_name).await?;
        
        // Generate README
        let readme_request = ReadmeGenerationRequest {
            analysis: analysis.clone(),
            template_style: self.config.template_style.clone(),
            include_badges: true,
            include_toc: true,
            include_contributing: true,
            include_license: true,
        };

        match self.anthropic_api.generate_readme(&readme_request).await {
            Ok(readme_content) => {
                let output_path = output_dir.join(format!("{}_README.md", repo_name));
                fs::write(&output_path, &readme_content)
                    .context("Failed to write README file")?;

                info!("README generated successfully: {}", output_path.display());

                Ok(GenerationResult {
                    repository_name: repo_name.to_string(),
                    success: true,
                    readme_content: Some(readme_content),
                    output_path: Some(output_path),
                    error: None,
                    tokens_used: None,
                })
            }
            Err(e) => {
                error!("Failed to generate README for {}: {}", repo_name, e);
                Ok(GenerationResult {
                    repository_name: repo_name.to_string(),
                    success: false,
                    readme_content: None,
                    output_path: None,
                    error: Some(e.to_string()),
                    tokens_used: None,
                })
            }
        }
    }

    pub async fn generate_batch(
        &self,
        username: &str,
        limit: Option<usize>,
        output_dir: &Path,
        skip_existing: bool,
    ) -> Result<Vec<GenerationResult>> {
        info!("Generating READMEs for user: {}", username);

        // Fetch repositories
        let mut repositories = self.github_api.get_user_repositories(username).await?;
        
        // Apply limit if specified
        if let Some(limit) = limit {
            repositories.truncate(limit);
        }

        // Filter out repositories with existing READMEs if requested
        if skip_existing {
            let mut filtered_repos = Vec::new();
            for repo in repositories {
                if !self.github_api.check_readme_exists(&repo.owner.login, &repo.name).await? {
                    filtered_repos.push(repo);
                }
            }
            repositories = filtered_repos;
        }

        info!("Processing {} repositories", repositories.len());

        // Create output directory
        fs::create_dir_all(output_dir)
            .context("Failed to create output directory")?;

        // Setup progress bar
        let pb = ProgressBar::new(repositories.len() as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}")
                .unwrap()
                .progress_chars("█▉▊▋▌▍▎▏  "),
        );

        let mut results = Vec::new();

        for (i, repo) in repositories.iter().enumerate() {
            pb.set_message(format!("Processing {}", repo.name));
            
            let result = self.generate_single(&repo.owner.login, &repo.name, output_dir).await?;
            results.push(result);

            pb.inc(1);

            // Rate limiting between repositories
            if i < repositories.len() - 1 {
                sleep(Duration::from_millis(self.config.rate_limit_delay)).await;
            }
        }

        pb.finish_with_message("Completed!");

        let successful = results.iter().filter(|r| r.success).count();
        let failed = results.len() - successful;

        println!("\n{} Generation complete!", "✓".green());
        println!("  {} Successful: {}", "✓".green(), successful);
        if failed > 0 {
            println!("  {} Failed: {}", "✗".red(), failed);
        }

        Ok(results)
    }

    pub async fn list_repositories(&self, username: &str, no_readme_only: bool) -> Result<()> {
        info!("Listing repositories for user: {}", username);

        let repositories = self.github_api.get_user_repositories(username).await?;
        
        println!("\n{} {} repositories found", "📂".cyan(), repositories.len());
        println!("{}", "─".repeat(80));

        for repo in repositories {
            let has_readme = if no_readme_only {
                !self.github_api.check_readme_exists(&repo.owner.login, &repo.name).await?
            } else {
                true
            };

            if has_readme {
                let readme_indicator = if self.github_api.check_readme_exists(&repo.owner.login, &repo.name).await? {
                    "📖".green()
                } else {
                    "❌".red()
                };

                let language = repo.language.as_deref().unwrap_or("Unknown");
                let description = repo.description.as_deref().unwrap_or("No description");

                println!(
                    "{} {} {} - {} ({})",
                    readme_indicator,
                    repo.name.bold(),
                    format!("⭐{}", repo.stargazers_count).yellow(),
                    description.italic(),
                    language.blue()
                );
            }
        }

        Ok(())
    }

    async fn analyze_repository(&self, owner: &str, repo_name: &str) -> Result<RepositoryAnalysis> {
        debug!("Analyzing repository {}/{}", owner, repo_name);

        // Get repository information
        let repository = self.github_api.get_repository(owner, repo_name).await?;
        
        // Get repository contents (root level)
        let contents = self.github_api.get_repository_contents(owner, repo_name, "").await?;
        
        // Get languages
        let languages = self.github_api.get_languages(owner, repo_name).await?;

        // Analyze file structure
        let file_structure = self.analyze_file_structure(&contents);
        
        // Find and analyze important files
        let dependencies = self.analyze_dependencies(owner, repo_name, &contents).await?;
        
        // Analyze code samples
        let code_samples = self.analyze_code_samples(owner, repo_name, &contents).await?;

        // Check for various indicators
        let readme_exists = self.github_api.check_readme_exists(owner, repo_name).await?;
        let has_tests = self.check_has_tests(&contents);
        let has_docs = self.check_has_docs(&contents);
        let has_ci = self.check_has_ci(&contents);

        // Determine project type
        let analysis = RepositoryAnalysis {
            repository: repository.clone(),
            file_structure: file_structure.clone(),
            dependencies: dependencies.clone(),
            code_samples: code_samples.clone(),
            readme_exists,
            has_tests,
            has_docs,
            has_ci,
            project_type: ProjectType::detect_from_analysis(&RepositoryAnalysis {
                repository,
                file_structure,
                dependencies,
                code_samples,
                readme_exists,
                has_tests,
                has_docs,
                has_ci,
                project_type: ProjectType::Other("temp".to_string()),
                languages: languages.clone(),
                key_files: Vec::new(),
            }),
            languages,
            key_files: self.identify_key_files(&contents),
        };

        Ok(analysis)
    }

    fn analyze_file_structure(&self, contents: &[ContentItem]) -> Vec<FileStructureItem> {
        contents
            .iter()
            .map(|item| {
                let importance = self.determine_file_importance(&item.name, &item.item_type);
                FileStructureItem {
                    name: item.name.clone(),
                    path: item.path.clone(),
                    item_type: item.item_type.clone(),
                    size: item.size,
                    importance,
                }
            })
            .collect()
    }

    fn determine_file_importance(&self, name: &str, item_type: &str) -> FileImportance {
        if item_type == "file" {
            match name.to_lowercase().as_str() {
                "package.json" | "cargo.toml" | "requirements.txt" | "go.mod" | "pom.xml" => {
                    FileImportance::Critical
                }
                name if name.starts_with("readme") => FileImportance::Critical,
                name if name.ends_with(".rs") || name.ends_with(".py") || name.ends_with(".js") => {
                    FileImportance::Important
                }
                name if name.contains("test") || name.contains("spec") => FileImportance::Moderate,
                name if name.ends_with(".md") || name.starts_with("doc") => FileImportance::Moderate,
                _ => FileImportance::Low,
            }
        } else {
            match name.to_lowercase().as_str() {
                "src" | "lib" => FileImportance::Important,
                "tests" | "test" | "docs" | "examples" => FileImportance::Moderate,
                _ => FileImportance::Low,
            }
        }
    }

    async fn analyze_dependencies(
        &self,
        owner: &str,
        repo_name: &str,
        contents: &[ContentItem],
    ) -> Result<HashMap<String, DependencyFile>> {
        let mut dependencies = HashMap::new();

        let dependency_files = [
            "package.json",
            "requirements.txt",
            "Cargo.toml",
            "go.mod",
            "pom.xml",
            "build.gradle",
            "composer.json",
            "Gemfile",
            "setup.py",
            "pyproject.toml",
        ];

        for item in contents {
            if dependency_files.contains(&item.name.as_str()) {
                if let Some(content) = self.github_api.get_file_content(owner, repo_name, &item.name).await? {
                    let file_type = DependencyType::from_filename(&item.name);
                    let parsed_dependencies = FileAnalyzer::parse_dependencies(&content, &file_type);

                    dependencies.insert(
                        item.name.clone(),
                        DependencyFile {
                            filename: item.name.clone(),
                            content: content.clone(),
                            file_type,
                            parsed_dependencies,
                        },
                    );
                }
            }
        }

        Ok(dependencies)
    }

    async fn analyze_code_samples(
        &self,
        owner: &str,
        repo_name: &str,
        contents: &[ContentItem],
    ) -> Result<HashMap<String, CodeSample>> {
        let mut code_samples = HashMap::new();
        let code_extensions = [".rs", ".py", ".js", ".ts", ".go", ".java", ".cpp", ".c"];

        let mut sample_count = 0;
        const MAX_SAMPLES: usize = 3;

        for item in contents {
            if sample_count >= MAX_SAMPLES {
                break;
            }

            if item.item_type == "file" && 
               code_extensions.iter().any(|ext| item.name.ends_with(ext)) &&
               item.size.unwrap_or(0) > 100 && // Skip very small files
               item.size.unwrap_or(0) < 10000 { // Skip very large files

                if let Some(content) = self.github_api.get_file_content(owner, repo_name, &item.name).await? {
                    let language = FileAnalyzer::detect_language(&item.name);
                    let lines_of_code = content.lines().count();
                    let complexity_score = FileAnalyzer::calculate_complexity(&content);

                    code_samples.insert(
                        item.name.clone(),
                        CodeSample {
                            filename: item.name.clone(),
                            language,
                            content: if content.len() > 2000 {
                                format!("{}...", &content[..2000])
                            } else {
                                content
                            },
                            lines_of_code,
                            complexity_score,
                        },
                    );

                    sample_count += 1;
                }
            }
        }

        Ok(code_samples)
    }

    fn check_has_tests(&self, contents: &[ContentItem]) -> bool {
        contents.iter().any(|item| {
            item.name.to_lowercase().contains("test") ||
            item.name.to_lowercase().contains("spec") ||
            item.item_type == "dir" && (item.name == "tests" || item.name == "test")
        })
    }

    fn check_has_docs(&self, contents: &[ContentItem]) -> bool {
        contents.iter().any(|item| {
            item.name.to_lowercase().contains("doc") ||
            item.name.ends_with(".md") ||
            item.item_type == "dir" && item.name == "docs"
        })
    }

    fn check_has_ci(&self, contents: &[ContentItem]) -> bool {
        contents.iter().any(|item| {
            item.name == ".github" ||
            item.name == ".gitlab-ci.yml" ||
            item.name == ".travis.yml" ||
            item.name == "circle.yml" ||
            item.name == "appveyor.yml"
        })
    }

    fn identify_key_files(&self, contents: &[ContentItem]) -> Vec<String> {
        contents
            .iter()
            .filter(|item| {
                matches!(
                    self.determine_file_importance(&item.name, &item.item_type),
                    FileImportance::Critical | FileImportance::Important
                )
            })
            .map(|item| item.name.clone())
            .collect()
    }
}