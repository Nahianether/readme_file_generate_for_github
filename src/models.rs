use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repository {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub description: Option<String>,
    pub private: bool,
    pub html_url: String,
    pub clone_url: String,
    pub language: Option<String>,
    pub topics: Vec<String>,
    pub homepage: Option<String>,
    pub size: u64,
    pub stargazers_count: u32,
    pub forks_count: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub pushed_at: DateTime<Utc>,
    pub owner: Owner,
    pub has_issues: bool,
    pub has_projects: bool,
    pub has_wiki: bool,
    pub has_pages: bool,
    pub archived: bool,
    pub disabled: bool,
    pub license: Option<License>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Owner {
    pub login: String,
    pub id: u64,
    pub avatar_url: String,
    pub html_url: String,
    #[serde(rename = "type")]
    pub owner_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    pub key: String,
    pub name: String,
    pub spdx_id: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentItem {
    #[serde(rename = "type")]
    pub item_type: String,
    pub name: String,
    pub path: String,
    pub size: Option<u64>,
    pub sha: String,
    pub url: String,
    pub html_url: String,
    pub git_url: String,
    pub download_url: Option<String>,
    pub content: Option<String>,
    pub encoding: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileContent {
    pub name: String,
    pub path: String,
    pub content: String,
    pub size: u64,
    pub encoding: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepositoryAnalysis {
    pub repository: Repository,
    pub file_structure: Vec<FileStructureItem>,
    pub dependencies: HashMap<String, DependencyFile>,
    pub code_samples: HashMap<String, CodeSample>,
    pub readme_exists: bool,
    pub has_tests: bool,
    pub has_docs: bool,
    pub has_ci: bool,
    pub project_type: ProjectType,
    pub languages: HashMap<String, u64>,
    pub key_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileStructureItem {
    pub name: String,
    pub path: String,
    pub item_type: String,
    pub size: Option<u64>,
    pub importance: FileImportance,
}

#[derive(Debug, Clone, Serialize)]
pub enum FileImportance {
    Critical,    // package.json, Cargo.toml, etc.
    Important,   // main source files
    Moderate,    // test files, docs
    Low,         // other files
}

#[derive(Debug, Clone, Serialize)]
pub struct DependencyFile {
    pub filename: String,
    pub content: String,
    pub file_type: DependencyType,
    pub parsed_dependencies: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub enum DependencyType {
    PackageJson,      // Node.js
    RequirementsTxt,  // Python
    CargoToml,        // Rust
    GoMod,           // Go
    PomXml,          // Java Maven
    BuildGradle,     // Java/Kotlin Gradle
    ComposerJson,    // PHP
    Gemfile,         // Ruby
    SetupPy,         // Python
    PyprojectToml,   // Python
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct CodeSample {
    pub filename: String,
    pub language: String,
    pub content: String,
    pub lines_of_code: usize,
    pub complexity_score: f32,
}

#[derive(Debug, Clone, Serialize)]
pub enum ProjectType {
    WebApplication,
    Library,
    CLI,
    API,
    Documentation,
    Configuration,
    Other(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct ReadmeGenerationRequest {
    pub analysis: RepositoryAnalysis,
    pub template_style: String,
    pub include_badges: bool,
    pub include_toc: bool,
    pub include_contributing: bool,
    pub include_license: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnthropicResponse {
    pub content: Vec<AnthropicContent>,
    pub model: String,
    pub role: String,
    pub stop_reason: Option<String>,
    pub stop_sequence: Option<String>,
    pub usage: Option<AnthropicUsage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnthropicContent {
    #[serde(rename = "type")]
    pub content_type: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnthropicUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicRequest {
    pub model: String,
    pub max_tokens: u32,
    pub messages: Vec<AnthropicMessage>,
    pub system: Option<String>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct GenerationResult {
    pub repository_name: String,
    pub success: bool,
    pub readme_content: Option<String>,
    pub output_path: Option<std::path::PathBuf>,
    pub error: Option<String>,
    pub tokens_used: Option<u32>,
}

impl DependencyType {
    pub fn from_filename(filename: &str) -> Self {
        match filename.to_lowercase().as_str() {
            "package.json" => Self::PackageJson,
            "requirements.txt" => Self::RequirementsTxt,
            "cargo.toml" => Self::CargoToml,
            "go.mod" => Self::GoMod,
            "pom.xml" => Self::PomXml,
            "build.gradle" | "build.gradle.kts" => Self::BuildGradle,
            "composer.json" => Self::ComposerJson,
            "gemfile" => Self::Gemfile,
            "setup.py" => Self::SetupPy,
            "pyproject.toml" => Self::PyprojectToml,
            _ => Self::Unknown,
        }
    }
}

impl ProjectType {
    pub fn detect_from_analysis(analysis: &RepositoryAnalysis) -> Self {
        // Check for web application indicators
        if analysis.dependencies.contains_key("package.json") {
            if let Some(pkg_json) = analysis.dependencies.get("package.json") {
                if pkg_json.content.contains("\"express\"") || 
                   pkg_json.content.contains("\"react\"") ||
                   pkg_json.content.contains("\"vue\"") ||
                   pkg_json.content.contains("\"angular\"") {
                    return Self::WebApplication;
                }
            }
        }

        // Check for CLI indicators
        if analysis.repository.name.contains("cli") ||
           analysis.file_structure.iter().any(|f| f.name == "bin" || f.name == "cmd") {
            return Self::CLI;
        }

        // Check for API indicators
        if analysis.dependencies.iter().any(|(_, dep)| {
            dep.content.contains("\"fastapi\"") ||
            dep.content.contains("\"flask\"") ||
            dep.content.contains("\"django\"") ||
            dep.content.contains("\"express\"") ||
            dep.content.contains("axum") ||
            dep.content.contains("warp")
        }) {
            return Self::API;
        }

        // Check for library indicators
        if analysis.dependencies.contains_key("Cargo.toml") {
            if let Some(cargo) = analysis.dependencies.get("Cargo.toml") {
                if cargo.content.contains("[lib]") {
                    return Self::Library;
                }
            }
        }

        // Check for documentation projects
        if analysis.file_structure.iter().any(|f| 
            f.name.contains("docs") || 
            f.name == "README.md" || 
            f.name.ends_with(".md")
        ) && analysis.code_samples.is_empty() {
            return Self::Documentation;
        }

        // Default fallback based on primary language
        match analysis.repository.language.as_deref() {
            Some("JavaScript") | Some("TypeScript") => Self::WebApplication,
            Some("Python") => Self::API,
            Some("Rust") | Some("Go") => Self::CLI,
            _ => Self::Other("Unknown".to_string()),
        }
    }
}