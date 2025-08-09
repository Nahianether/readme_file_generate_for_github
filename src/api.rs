use anyhow::{Context, Result, anyhow};
use reqwest::{Client, header::{HeaderMap, HeaderValue, AUTHORIZATION, USER_AGENT}};
use std::time::Duration;
use tokio::time::sleep;
use tracing::debug;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

use crate::models::*;

pub struct GitHubApi {
    client: Client,
    token: String,
    rate_limit_delay: Duration,
}

impl GitHubApi {
    pub fn new(token: String, rate_limit_delay: Duration) -> Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("token {}", token))
                .context("Invalid GitHub token")?,
        );
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static("github-readme-generator/0.1.0"),
        );

        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            client,
            token,
            rate_limit_delay,
        })
    }

    pub async fn get_user_repositories(&self, username: &str) -> Result<Vec<Repository>> {
        let mut repositories = Vec::new();
        let mut page = 1;

        loop {
            debug!("Fetching repositories page {} for user {}", page, username);
            
            let url = format!("https://api.github.com/users/{}/repos", username);
            let response = self
                .client
                .get(&url)
                .query(&[("page", page.to_string().as_str()), ("per_page", "100"), ("sort", "updated")])
                .send()
                .await
                .context("Failed to fetch repositories")?;

            if !response.status().is_success() {
                return Err(anyhow!("GitHub API error: {}", response.status()));
            }

            let page_repos: Vec<Repository> = response
                .json()
                .await
                .context("Failed to parse repositories response")?;

            if page_repos.is_empty() {
                break;
            }

            repositories.extend(page_repos);
            page += 1;

            // Rate limiting
            sleep(self.rate_limit_delay).await;
        }

        debug!("Found {} repositories for user {}", repositories.len(), username);
        Ok(repositories)
    }

    pub async fn get_repository(&self, owner: &str, repo: &str) -> Result<Repository> {
        debug!("Fetching repository {}/{}", owner, repo);
        
        let url = format!("https://api.github.com/repos/{}/{}", owner, repo);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch repository")?;

        if !response.status().is_success() {
            return Err(anyhow!("GitHub API error: {} - {}", response.status(), response.text().await?));
        }

        let repository = response
            .json()
            .await
            .context("Failed to parse repository response")?;

        Ok(repository)
    }

    pub async fn get_repository_contents(&self, owner: &str, repo: &str, path: &str) -> Result<Vec<ContentItem>> {
        debug!("Fetching contents for {}/{} at path: {}", owner, repo, path);
        
        let url = format!("https://api.github.com/repos/{}/{}/contents/{}", owner, repo, path);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch repository contents")?;

        if !response.status().is_success() {
            if response.status() == 404 {
                return Ok(Vec::new());
            }
            return Err(anyhow!("GitHub API error: {}", response.status()));
        }

        let contents = response
            .json()
            .await
            .context("Failed to parse contents response")?;

        sleep(self.rate_limit_delay).await;
        Ok(contents)
    }

    pub async fn get_file_content(&self, owner: &str, repo: &str, path: &str) -> Result<Option<String>> {
        debug!("Fetching file content for {}/{}: {}", owner, repo, path);
        
        let url = format!("https://api.github.com/repos/{}/{}/contents/{}", owner, repo, path);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch file content")?;

        if !response.status().is_success() {
            if response.status() == 404 {
                return Ok(None);
            }
            return Err(anyhow!("GitHub API error: {}", response.status()));
        }

        let file_item: ContentItem = response
            .json()
            .await
            .context("Failed to parse file content response")?;

        if let Some(content) = file_item.content {
            if let Some(encoding) = file_item.encoding {
                if encoding == "base64" {
                    match BASE64.decode(&content) {
                        Ok(decoded) => {
                            if let Ok(text) = String::from_utf8(decoded) {
                                return Ok(Some(text));
                            }
                        }
                        Err(_) => return Ok(None),
                    }
                }
            } else {
                return Ok(Some(content));
            }
        }

        Ok(None)
    }

    pub async fn check_readme_exists(&self, owner: &str, repo: &str) -> Result<bool> {
        let readme_files = ["README.md", "readme.md", "README.rst", "readme.rst", "README.txt", "readme.txt"];
        
        for readme in &readme_files {
            if self.get_file_content(owner, repo, readme).await?.is_some() {
                return Ok(true);
            }
        }
        
        Ok(false)
    }

    pub async fn get_languages(&self, owner: &str, repo: &str) -> Result<std::collections::HashMap<String, u64>> {
        debug!("Fetching languages for {}/{}", owner, repo);
        
        let url = format!("https://api.github.com/repos/{}/{}/languages", owner, repo);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch languages")?;

        if !response.status().is_success() {
            return Err(anyhow!("GitHub API error: {}", response.status()));
        }

        let languages = response
            .json()
            .await
            .context("Failed to parse languages response")?;

        sleep(self.rate_limit_delay).await;
        Ok(languages)
    }
}

pub struct AnthropicApi {
    client: Client,
    api_key: String,
}

impl AnthropicApi {
    pub fn new(api_key: String) -> Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", api_key))
                .context("Invalid Anthropic API key")?,
        );
        headers.insert(
            "anthropic-version",
            HeaderValue::from_static("2023-06-01"),
        );
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static("github-readme-generator/0.1.0"),
        );

        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(60))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            client,
            api_key,
        })
    }

    pub async fn generate_readme(&self, request: &ReadmeGenerationRequest) -> Result<String> {
        debug!("Generating README with Anthropic API");
        
        let system_prompt = self.create_system_prompt(request);
        let user_prompt = self.create_user_prompt(request);

        let anthropic_request = AnthropicRequest {
            model: "claude-3-sonnet-20240229".to_string(),
            max_tokens: 4000,
            messages: vec![AnthropicMessage {
                role: "user".to_string(),
                content: user_prompt,
            }],
            system: Some(system_prompt),
            temperature: Some(0.7),
        };

        let response = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .json(&anthropic_request)
            .send()
            .await
            .context("Failed to send request to Anthropic API")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("Anthropic API error: {} - {}", status, error_text));
        }

        let anthropic_response: AnthropicResponse = response
            .json()
            .await
            .context("Failed to parse Anthropic API response")?;

        if let Some(content) = anthropic_response.content.first() {
            Ok(content.text.clone())
        } else {
            Err(anyhow!("No content in Anthropic API response"))
        }
    }

    fn create_system_prompt(&self, request: &ReadmeGenerationRequest) -> String {
        format!(
            r#"You are an expert technical writer and software engineer specializing in creating high-quality README files for GitHub repositories.

Your task is to analyze the provided repository information and create a comprehensive, well-structured README file that follows best practices for technical documentation.

Template Style: {}
Include Badges: {}
Include TOC: {}
Include Contributing: {}
Include License: {}

Guidelines:
1. Write clear, concise, and professional documentation
2. Use appropriate markdown formatting and structure
3. Include relevant code examples where appropriate
4. Make installation and usage instructions clear and actionable
5. Highlight key features and functionality
6. Ensure the README is accessible to both beginners and experienced developers
7. Use proper grammar, spelling, and technical terminology
8. Structure the content logically with appropriate headings

Focus on creating practical, useful documentation that helps users understand and use the project effectively."#,
            request.template_style,
            request.include_badges,
            request.include_toc,
            request.include_contributing,
            request.include_license
        )
    }

    fn create_user_prompt(&self, request: &ReadmeGenerationRequest) -> String {
        let analysis = &request.analysis;
        
        format!(
            r#"Please create a README file for the following GitHub repository:

**Repository Information:**
- Name: {}
- Description: {}
- Language: {}
- Stars: {}
- Forks: {}
- License: {}
- Homepage: {}

**Project Analysis:**
- Project Type: {:?}
- Has Tests: {}
- Has Documentation: {}
- Has CI/CD: {}
- Repository Size: {} KB

**File Structure:**
{}

**Dependencies:**
{}

**Languages Used:**
{}

**Code Samples:**
{}

**Key Files:**
{}

Please create a comprehensive README file that accurately represents this project, includes appropriate installation and usage instructions, and follows the specified template style. Make sure the content is engaging, informative, and professionally written."#,
            analysis.repository.name,
            analysis.repository.description.as_deref().unwrap_or("No description available"),
            analysis.repository.language.as_deref().unwrap_or("Unknown"),
            analysis.repository.stargazers_count,
            analysis.repository.forks_count,
            analysis.repository.license.as_ref().map(|l| l.name.as_str()).unwrap_or("No license"),
            analysis.repository.homepage.as_deref().unwrap_or("No homepage"),
            analysis.project_type,
            analysis.has_tests,
            analysis.has_docs,
            analysis.has_ci,
            analysis.repository.size,
            self.format_file_structure(&analysis.file_structure),
            self.format_dependencies(&analysis.dependencies),
            self.format_languages(&analysis.languages),
            self.format_code_samples(&analysis.code_samples),
            analysis.key_files.join(", ")
        )
    }

    fn format_file_structure(&self, structure: &[FileStructureItem]) -> String {
        structure
            .iter()
            .take(20) // Limit to avoid too much detail
            .map(|item| {
                let icon = if item.item_type == "dir" { "📁" } else { "📄" };
                let size = item.size.map(|s| format!(" ({}B)", s)).unwrap_or_default();
                format!("{} {}{}", icon, item.name, size)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn format_dependencies(&self, deps: &std::collections::HashMap<String, DependencyFile>) -> String {
        if deps.is_empty() {
            return "No dependency files found".to_string();
        }

        deps.iter()
            .map(|(name, dep)| {
                format!(
                    "- {} ({:?}): {} dependencies",
                    name,
                    dep.file_type,
                    dep.parsed_dependencies.len()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn format_languages(&self, languages: &std::collections::HashMap<String, u64>) -> String {
        if languages.is_empty() {
            return "No language information available".to_string();
        }

        let total: u64 = languages.values().sum();
        languages
            .iter()
            .map(|(lang, bytes)| {
                let percentage = if total > 0 {
                    (*bytes as f64 / total as f64 * 100.0).round() as u32
                } else {
                    0
                };
                format!("- {}: {}% ({} bytes)", lang, percentage, bytes)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn format_code_samples(&self, samples: &std::collections::HashMap<String, CodeSample>) -> String {
        if samples.is_empty() {
            return "No code samples available".to_string();
        }

        samples
            .iter()
            .take(3) // Limit to avoid too much content
            .map(|(name, sample)| {
                let preview = if sample.content.len() > 200 {
                    format!("{}...", &sample.content[..200])
                } else {
                    sample.content.clone()
                };
                format!(
                    "**{}** ({}): {} lines, complexity: {:.2}\n```{}\n{}\n```",
                    name,
                    sample.language,
                    sample.lines_of_code,
                    sample.complexity_score,
                    sample.language.to_lowercase(),
                    preview
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}