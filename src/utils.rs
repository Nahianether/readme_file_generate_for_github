use crate::models::DependencyType;

pub struct FileAnalyzer;

impl FileAnalyzer {
    pub fn detect_language(filename: &str) -> String {
        let extension = filename.split('.').last().unwrap_or("");
        
        match extension.to_lowercase().as_str() {
            "rs" => "Rust".to_string(),
            "py" => "Python".to_string(),
            "js" => "JavaScript".to_string(),
            "ts" => "TypeScript".to_string(),
            "go" => "Go".to_string(),
            "java" => "Java".to_string(),
            "cpp" | "cc" | "cxx" => "C++".to_string(),
            "c" => "C".to_string(),
            "rb" => "Ruby".to_string(),
            "php" => "PHP".to_string(),
            "cs" => "C#".to_string(),
            "swift" => "Swift".to_string(),
            "kt" => "Kotlin".to_string(),
            "scala" => "Scala".to_string(),
            "clj" => "Clojure".to_string(),
            "hs" => "Haskell".to_string(),
            "elm" => "Elm".to_string(),
            "dart" => "Dart".to_string(),
            "r" => "R".to_string(),
            "jl" => "Julia".to_string(),
            "ml" => "OCaml".to_string(),
            "fs" => "F#".to_string(),
            "ex" | "exs" => "Elixir".to_string(),
            "erl" => "Erlang".to_string(),
            "nim" => "Nim".to_string(),
            "zig" => "Zig".to_string(),
            "lua" => "Lua".to_string(),
            "pl" => "Perl".to_string(),
            "sh" | "bash" => "Shell".to_string(),
            "ps1" => "PowerShell".to_string(),
            "sql" => "SQL".to_string(),
            "html" => "HTML".to_string(),
            "css" => "CSS".to_string(),
            "scss" | "sass" => "Sass".to_string(),
            "less" => "Less".to_string(),
            "vue" => "Vue".to_string(),
            "jsx" => "JSX".to_string(),
            "tsx" => "TSX".to_string(),
            "md" => "Markdown".to_string(),
            "json" => "JSON".to_string(),
            "xml" => "XML".to_string(),
            "yaml" | "yml" => "YAML".to_string(),
            "toml" => "TOML".to_string(),
            "ini" => "INI".to_string(),
            "dockerfile" => "Dockerfile".to_string(),
            _ => "Unknown".to_string(),
        }
    }

    pub fn calculate_complexity(content: &str) -> f32 {
        let lines = content.lines().collect::<Vec<_>>();
        let total_lines = lines.len() as f32;
        
        if total_lines == 0.0 {
            return 0.0;
        }

        let mut complexity_score = 0.0;

        // Count complexity indicators
        let complexity_keywords = [
            "if", "else", "elif", "while", "for", "loop", "match", "switch",
            "case", "try", "catch", "except", "async", "await", "fn", "function",
            "class", "struct", "enum", "trait", "interface", "impl",
        ];

        for line in &lines {
            let line_lower = line.to_lowercase();
            
            // Nested blocks (indentation)
            let indent_level = line.len() - line.trim_start().len();
            complexity_score += (indent_level as f32) * 0.1;

            // Control flow keywords
            for keyword in &complexity_keywords {
                if line_lower.contains(keyword) {
                    complexity_score += 1.0;
                }
            }

            // Function calls
            if line.contains('(') && line.contains(')') {
                complexity_score += 0.5;
            }

            // Nested parentheses/brackets
            let nesting = line.chars().fold(0i32, |acc, c| {
                match c {
                    '(' | '[' | '{' => acc + 1,
                    ')' | ']' | '}' => acc - 1,
                    _ => acc,
                }
            }).abs() as f32;
            complexity_score += nesting as f32 * 0.2;
        }

        // Normalize by number of lines
        complexity_score / total_lines
    }

    pub fn parse_dependencies(content: &str, file_type: &DependencyType) -> Vec<String> {
        match file_type {
            DependencyType::PackageJson => Self::parse_package_json(content),
            DependencyType::RequirementsTxt => Self::parse_requirements_txt(content),
            DependencyType::CargoToml => Self::parse_cargo_toml(content),
            DependencyType::GoMod => Self::parse_go_mod(content),
            DependencyType::PomXml => Self::parse_pom_xml(content),
            DependencyType::BuildGradle => Self::parse_build_gradle(content),
            DependencyType::ComposerJson => Self::parse_composer_json(content),
            DependencyType::Gemfile => Self::parse_gemfile(content),
            DependencyType::SetupPy => Self::parse_setup_py(content),
            DependencyType::PyprojectToml => Self::parse_pyproject_toml(content),
            DependencyType::Unknown => Vec::new(),
        }
    }

    fn parse_package_json(content: &str) -> Vec<String> {
        let mut dependencies = Vec::new();
        
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(content) {
            if let Some(deps) = json.get("dependencies").and_then(|d| d.as_object()) {
                dependencies.extend(deps.keys().cloned());
            }
            if let Some(dev_deps) = json.get("devDependencies").and_then(|d| d.as_object()) {
                dependencies.extend(dev_deps.keys().cloned());
            }
        }
        
        dependencies
    }

    fn parse_requirements_txt(content: &str) -> Vec<String> {
        content
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    None
                } else {
                    // Extract package name (before ==, >=, etc.)
                    Some(
                        line.split(|c: char| c == '=' || c == '<' || c == '>' || c == '!')
                            .next()
                            .unwrap_or(line)
                            .trim()
                            .to_string(),
                    )
                }
            })
            .collect()
    }

    fn parse_cargo_toml(content: &str) -> Vec<String> {
        let mut dependencies = Vec::new();
        
        if let Ok(toml_value) = toml::from_str::<toml::Value>(content) {
            if let Some(deps) = toml_value.get("dependencies").and_then(|d| d.as_table()) {
                dependencies.extend(deps.keys().cloned());
            }
            if let Some(dev_deps) = toml_value.get("dev-dependencies").and_then(|d| d.as_table()) {
                dependencies.extend(dev_deps.keys().cloned());
            }
        }
        
        dependencies
    }

    fn parse_go_mod(content: &str) -> Vec<String> {
        content
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.starts_with("require ") || line.starts_with("\t") {
                    let parts: Vec<&str> = line.trim().split_whitespace().collect();
                    if parts.len() >= 2 && !parts[0].starts_with("//") {
                        Some(parts[0].to_string())
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .collect()
    }

    fn parse_pom_xml(content: &str) -> Vec<String> {
        let mut dependencies = Vec::new();
        let lines: Vec<&str> = content.lines().collect();
        let mut in_dependencies = false;
        
        for line in lines {
            let line = line.trim();
            if line.contains("<dependencies>") {
                in_dependencies = true;
            } else if line.contains("</dependencies>") {
                in_dependencies = false;
            } else if in_dependencies && line.starts_with("<groupId>") && line.contains("</groupId>") {
                if let Some(start) = line.find("<groupId>") {
                    if let Some(end) = line.find("</groupId>") {
                        let group_id = &line[start + 9..end];
                        dependencies.push(group_id.to_string());
                    }
                }
            }
        }
        
        dependencies
    }

    fn parse_build_gradle(content: &str) -> Vec<String> {
        content
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.contains("implementation ") || line.contains("compile ") || line.contains("api ") {
                    // Extract dependency name from strings like: implementation 'com.example:library:1.0'
                    if let Some(start) = line.find('\'') {
                        if let Some(end) = line.rfind('\'') {
                            if start < end {
                                let dep = &line[start + 1..end];
                                if let Some(colon_pos) = dep.find(':') {
                                    return Some(dep[..colon_pos].to_string());
                                }
                            }
                        }
                    }
                    if let Some(start) = line.find('"') {
                        if let Some(end) = line.rfind('"') {
                            if start < end {
                                let dep = &line[start + 1..end];
                                if let Some(colon_pos) = dep.find(':') {
                                    return Some(dep[..colon_pos].to_string());
                                }
                            }
                        }
                    }
                }
                None
            })
            .collect()
    }

    fn parse_composer_json(content: &str) -> Vec<String> {
        let mut dependencies = Vec::new();
        
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(content) {
            if let Some(require) = json.get("require").and_then(|d| d.as_object()) {
                dependencies.extend(require.keys().cloned());
            }
            if let Some(require_dev) = json.get("require-dev").and_then(|d| d.as_object()) {
                dependencies.extend(require_dev.keys().cloned());
            }
        }
        
        dependencies
    }

    fn parse_gemfile(content: &str) -> Vec<String> {
        content
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.starts_with("gem ") && !line.starts_with('#') {
                    // Extract gem name from: gem 'name' or gem "name"
                    if let Some(start) = line.find('\'') {
                        if let Some(end) = line[start + 1..].find('\'') {
                            return Some(line[start + 1..start + 1 + end].to_string());
                        }
                    }
                    if let Some(start) = line.find('"') {
                        if let Some(end) = line[start + 1..].find('"') {
                            return Some(line[start + 1..start + 1 + end].to_string());
                        }
                    }
                }
                None
            })
            .collect()
    }

    fn parse_setup_py(content: &str) -> Vec<String> {
        let mut dependencies = Vec::new();
        let mut in_install_requires = false;
        
        for line in content.lines() {
            let line = line.trim();
            if line.contains("install_requires") {
                in_install_requires = true;
            } else if in_install_requires && (line.contains(']') || line.contains(')')) {
                in_install_requires = false;
            } else if in_install_requires {
                // Extract dependency names from strings
                if let Some(start) = line.find('\'') {
                    if let Some(end) = line.rfind('\'') {
                        if start < end {
                            let dep = &line[start + 1..end];
                            dependencies.push(dep.split(">=").next().unwrap_or(dep).split("==").next().unwrap_or(dep).trim().to_string());
                        }
                    }
                }
                if let Some(start) = line.find('"') {
                    if let Some(end) = line.rfind('"') {
                        if start < end {
                            let dep = &line[start + 1..end];
                            dependencies.push(dep.split(">=").next().unwrap_or(dep).split("==").next().unwrap_or(dep).trim().to_string());
                        }
                    }
                }
            }
        }
        
        dependencies
    }

    fn parse_pyproject_toml(content: &str) -> Vec<String> {
        let mut dependencies = Vec::new();
        
        if let Ok(toml_value) = toml::from_str::<toml::Value>(content) {
            if let Some(project) = toml_value.get("project") {
                if let Some(deps) = project.get("dependencies").and_then(|d| d.as_array()) {
                    for dep in deps {
                        if let Some(dep_str) = dep.as_str() {
                            let dep_name = dep_str.split(">=").next().unwrap_or(dep_str)
                                .split("==").next().unwrap_or(dep_str)
                                .split("[").next().unwrap_or(dep_str)
                                .trim();
                            dependencies.push(dep_name.to_string());
                        }
                    }
                }
            }
        }
        
        dependencies
    }
}