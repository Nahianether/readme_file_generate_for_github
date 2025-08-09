use handlebars::Handlebars;
use serde_json::json;
use crate::models::RepositoryAnalysis;

pub struct ReadmeTemplates;

impl ReadmeTemplates {
    pub fn get_comprehensive_template() -> &'static str {
        r#"# {{repository.name}}

{{#if repository.description}}
{{repository.description}}
{{/if}}

{{#if badges}}
{{#each badges}}
{{this}} 
{{/each}}
{{/if}}

{{#if include_toc}}
## Table of Contents

- [Installation](#installation)
- [Usage](#usage)
{{#if features}}
- [Features](#features)
{{/if}}
{{#if api_reference}}
- [API Reference](#api-reference)
{{/if}}
- [Contributing](#contributing)
- [License](#license)
{{/if}}

## Installation

{{#if dependencies}}
{{#each dependencies}}
### {{@key}}

```bash
{{#if (eq file_type "PackageJson")}}
npm install
{{else if (eq file_type "CargoToml")}}
cargo build
{{else if (eq file_type "RequirementsTxt")}}
pip install -r requirements.txt
{{else if (eq file_type "GoMod")}}
go mod download
{{else}}
# Install dependencies listed in {{filename}}
{{/if}}
```
{{/each}}
{{else}}
```bash
# Add installation instructions here
```
{{/if}}

## Usage

{{#if code_samples}}
{{#each code_samples}}
### {{filename}}

```{{language}}
{{content}}
```
{{/each}}
{{else}}
```bash
# Add usage examples here
```
{{/if}}

{{#if features}}
## Features

{{#each features}}
- {{this}}
{{/each}}
{{/if}}

{{#if project_type}}
## Project Type

This project is classified as: **{{project_type}}**
{{/if}}

{{#if languages}}
## Languages

{{#each languages}}
- **{{@key}}**: {{this}} bytes
{{/each}}
{{/if}}

{{#if has_tests}}
## Running Tests

```bash
{{#if (contains dependencies "package.json")}}
npm test
{{else if (contains dependencies "Cargo.toml")}}
cargo test
{{else if (contains dependencies "requirements.txt")}}
python -m pytest
{{else}}
# Add test running instructions
{{/if}}
```
{{/if}}

{{#if include_contributing}}
## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

{{#if has_tests}}
Please make sure to run tests before submitting your changes.
{{/if}}
{{/if}}

{{#if include_license}}
## License

{{#if repository.license}}
This project is licensed under the {{repository.license.name}} License - see the LICENSE file for details.
{{else}}
This project is open source. Please add a license file.
{{/if}}
{{/if}}

{{#if repository.homepage}}
## Links

- [Homepage]({{repository.homepage}})
{{/if}}
- [Repository]({{repository.html_url}})
{{#if repository.has_issues}}
- [Issues]({{repository.html_url}}/issues)
{{/if}}
"#
    }

    pub fn get_minimal_template() -> &'static str {
        r#"# {{repository.name}}

{{#if repository.description}}
{{repository.description}}
{{/if}}

## Installation

{{#if main_dependency}}
```bash
{{main_dependency.install_command}}
```
{{else}}
```bash
# Add installation instructions
```
{{/if}}

## Usage

{{#if main_code_sample}}
```{{main_code_sample.language}}
{{main_code_sample.content}}
```
{{else}}
```bash
# Add usage example
```
{{/if}}

{{#if repository.license}}
## License

{{repository.license.name}}
{{/if}}
"#
    }

    pub fn get_technical_template() -> &'static str {
        r#"# {{repository.name}}

{{#if repository.description}}
{{repository.description}}
{{/if}}

{{#if badges}}
{{#each badges}}
{{this}} 
{{/each}}
{{/if}}

## Overview

{{#if project_type}}
**Project Type:** {{project_type}}
{{/if}}
{{#if repository.language}}
**Primary Language:** {{repository.language}}
{{/if}}
{{#if repository.size}}
**Repository Size:** {{repository.size}} KB
{{/if}}

## Architecture

{{#if file_structure}}
### Project Structure

```
{{#each file_structure}}
{{#if (eq item_type "dir")}}
📁 {{name}}/
{{else}}
📄 {{name}}{{#if size}} ({{size}} bytes){{/if}}
{{/if}}
{{/each}}
```
{{/if}}

### Key Components

{{#if key_files}}
{{#each key_files}}
- **{{this}}**: {{this}}
{{/each}}
{{/if}}

## Installation

{{#if dependencies}}
### Prerequisites

{{#each dependencies}}
- {{filename}}: {{parsed_dependencies.length}} dependencies
{{/each}}

### Setup

{{#each dependencies}}
```bash
{{#if (eq file_type "PackageJson")}}
npm install
{{else if (eq file_type "CargoToml")}}
cargo build --release
{{else if (eq file_type "RequirementsTxt")}}
pip install -r requirements.txt
{{else if (eq file_type "GoMod")}}
go mod download && go build
{{else}}
# Install dependencies from {{filename}}
{{/if}}
```
{{/each}}
{{/if}}

## API Reference

{{#if code_samples}}
{{#each code_samples}}
### {{filename}}

**Language:** {{language}}  
**Complexity Score:** {{complexity_score}}  
**Lines of Code:** {{lines_of_code}}

```{{language}}
{{content}}
```
{{/each}}
{{/if}}

## Development

{{#if has_tests}}
### Testing

```bash
{{#if (contains dependencies "package.json")}}
npm test
npm run test:coverage
{{else if (contains dependencies "Cargo.toml")}}
cargo test
cargo test --release
{{else if (contains dependencies "requirements.txt")}}
python -m pytest
python -m pytest --cov
{{else}}
# Run tests
{{/if}}
```
{{/if}}

{{#if has_ci}}
### Continuous Integration

This project uses automated CI/CD pipelines for testing and deployment.
{{/if}}

## Performance

{{#if languages}}
### Language Distribution

{{#each languages}}
- **{{@key}}**: {{this}} bytes ({{percentage}}%)
{{/each}}
{{/if}}

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

### Development Setup

1. Clone the repository
2. Install dependencies (see Installation section)
3. Run tests to verify setup
4. Create a feature branch
5. Make your changes
6. Run tests and linting
7. Submit a pull request

{{#if repository.license}}
## License

Licensed under {{repository.license.name}}. See [LICENSE](LICENSE) for details.
{{/if}}
"#
    }

    pub fn render_template(
        template: &str,
        analysis: &RepositoryAnalysis,
        include_badges: bool,
        include_toc: bool,
        include_contributing: bool,
        include_license: bool,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut handlebars = Handlebars::new();
        handlebars.register_template_string("readme", template)?;

        // Prepare template data
        let mut data = json!({
            "repository": analysis.repository,
            "file_structure": analysis.file_structure,
            "dependencies": analysis.dependencies,
            "code_samples": analysis.code_samples,
            "project_type": format!("{:?}", analysis.project_type),
            "languages": analysis.languages,
            "key_files": analysis.key_files,
            "has_tests": analysis.has_tests,
            "has_docs": analysis.has_docs,
            "has_ci": analysis.has_ci,
            "include_toc": include_toc,
            "include_contributing": include_contributing,
            "include_license": include_license,
        });

        // Add badges if requested
        if include_badges {
            let mut badges = Vec::new();
            
            if let Some(language) = &analysis.repository.language {
                badges.push(format!("![{}](https://img.shields.io/badge/language-{}-blue)", language, language));
            }
            
            if let Some(license) = &analysis.repository.license {
                badges.push(format!("![License](https://img.shields.io/badge/license-{}-green)", 
                    license.name.replace(' ', "%20")));
            }
            
            badges.push(format!("![Stars](https://img.shields.io/github/stars/{}/{})", 
                analysis.repository.owner.login, analysis.repository.name));
            
            badges.push(format!("![Forks](https://img.shields.io/github/forks/{}/{})", 
                analysis.repository.owner.login, analysis.repository.name));

            data["badges"] = json!(badges);
        }

        // Add main dependency for minimal template
        if let Some((_, dep)) = analysis.dependencies.iter().next() {
            data["main_dependency"] = json!({
                "install_command": Self::get_install_command(&dep.file_type),
                "type": format!("{:?}", dep.file_type)
            });
        }

        // Add main code sample for minimal template
        if let Some((_, sample)) = analysis.code_samples.iter().next() {
            data["main_code_sample"] = json!(sample);
        }

        // Calculate language percentages
        let total_bytes: u64 = analysis.languages.values().sum();
        if total_bytes > 0 {
            let mut languages_with_percentage = json!({});
            for (lang, bytes) in &analysis.languages {
                let percentage = (*bytes as f64 / total_bytes as f64 * 100.0).round() as u32;
                languages_with_percentage[lang] = json!({
                    "bytes": bytes,
                    "percentage": percentage
                });
            }
            data["languages"] = languages_with_percentage;
        }

        let rendered = handlebars.render("readme", &data)?;
        Ok(rendered)
    }

    fn get_install_command(dep_type: &crate::models::DependencyType) -> String {
        match dep_type {
            crate::models::DependencyType::PackageJson => "npm install".to_string(),
            crate::models::DependencyType::CargoToml => "cargo build".to_string(),
            crate::models::DependencyType::RequirementsTxt => "pip install -r requirements.txt".to_string(),
            crate::models::DependencyType::GoMod => "go mod download".to_string(),
            crate::models::DependencyType::PomXml => "mvn install".to_string(),
            crate::models::DependencyType::BuildGradle => "./gradlew build".to_string(),
            crate::models::DependencyType::ComposerJson => "composer install".to_string(),
            crate::models::DependencyType::Gemfile => "bundle install".to_string(),
            crate::models::DependencyType::SetupPy => "pip install -e .".to_string(),
            crate::models::DependencyType::PyprojectToml => "pip install -e .".to_string(),
            crate::models::DependencyType::Unknown => "# Add installation command".to_string(),
        }
    }
}