#![allow(dead_code)]

use ratatui::style::Color;

// One Dark theme colors
pub const ADDED: Color = Color::Rgb(152, 195, 121); // #98c379 - green
pub const MODIFIED: Color = Color::Rgb(97, 175, 239); // #61afef - blue
pub const DELETED: Color = Color::Rgb(224, 108, 117); // #e06c75 - red
pub const DIMMED: Color = Color::Rgb(92, 99, 112); // #5c6370 - gray

pub const BORDER_FOCUSED: Color = Color::Rgb(97, 175, 239); // bright blue
pub const BORDER_UNFOCUSED: Color = Color::Rgb(60, 60, 60); // dim gray
pub const BG_DARK: Color = Color::Rgb(30, 33, 39); // #1e2127
pub const TEXT: Color = Color::Rgb(171, 178, 191); // #abb2bf
pub const TEXT_BRIGHT: Color = Color::Rgb(220, 223, 228); // #dcdfe4

// NerdFont icons for file types
pub mod icons {
    // File status
    pub const ADDED: &str = ""; // plus
    pub const MODIFIED: &str = ""; // pencil
    pub const DELETED: &str = ""; // trash
    pub const RENAMED: &str = "󰑕"; // arrow right

    // Directories
    pub const DIR_CLOSED: &str = "";
    pub const DIR_OPEN: &str = "";

    // Common file types
    pub const RUST: &str = "";
    pub const PYTHON: &str = "";
    pub const JAVASCRIPT: &str = "";
    pub const TYPESCRIPT: &str = "";
    pub const GO: &str = "";
    pub const C: &str = "";
    pub const CPP: &str = "";
    pub const JAVA: &str = "";
    pub const RUBY: &str = "";
    pub const PHP: &str = "";
    pub const SWIFT: &str = "";
    pub const KOTLIN: &str = "";

    // Web
    pub const HTML: &str = "";
    pub const CSS: &str = "";
    pub const SCSS: &str = "";
    pub const VUE: &str = "";
    pub const REACT: &str = "";

    // Config/Data
    pub const JSON: &str = "";
    pub const YAML: &str = "";
    pub const TOML: &str = "";
    pub const XML: &str = "󰗀";
    pub const ENV: &str = "";

    // Docs
    pub const MARKDOWN: &str = "";
    pub const README: &str = "";
    pub const LICENSE: &str = "";
    pub const TXT: &str = "";

    // Git
    pub const GIT: &str = "";
    pub const GITIGNORE: &str = "";

    // Build/Config
    pub const DOCKER: &str = "";
    pub const MAKEFILE: &str = "";
    pub const SHELL: &str = "";
    pub const NIX: &str = "";

    // Images
    pub const IMAGE: &str = "";

    // Default
    pub const FILE: &str = "";
}

/// Get the appropriate icon for a file path
pub fn icon_for_file(path: &str) -> &'static str {
    let filename = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let ext = filename.rsplit('.').next().unwrap_or("");

    // Special filenames first
    match filename.as_str() {
        "cargo.toml" | "cargo.lock" => return icons::RUST,
        "package.json" | "package-lock.json" => return icons::JAVASCRIPT,
        "readme.md" | "readme" => return icons::README,
        "license" | "license.md" | "license.txt" => return icons::LICENSE,
        "dockerfile" | "docker-compose.yml" | "docker-compose.yaml" => return icons::DOCKER,
        "makefile" => return icons::MAKEFILE,
        ".gitignore" | ".gitattributes" => return icons::GITIGNORE,
        ".env" | ".env.local" | ".env.example" => return icons::ENV,
        "flake.nix" | "shell.nix" | "default.nix" => return icons::NIX,
        _ => {}
    }

    // By extension
    match ext {
        "rs" => icons::RUST,
        "py" | "pyi" | "pyc" => icons::PYTHON,
        "js" | "mjs" | "cjs" => icons::JAVASCRIPT,
        "ts" | "mts" | "cts" => icons::TYPESCRIPT,
        "tsx" | "jsx" => icons::REACT,
        "go" => icons::GO,
        "c" | "h" => icons::C,
        "cpp" | "cc" | "cxx" | "hpp" | "hxx" => icons::CPP,
        "java" => icons::JAVA,
        "rb" => icons::RUBY,
        "php" => icons::PHP,
        "swift" => icons::SWIFT,
        "kt" | "kts" => icons::KOTLIN,
        "html" | "htm" => icons::HTML,
        "css" => icons::CSS,
        "scss" | "sass" | "less" => icons::SCSS,
        "vue" => icons::VUE,
        "json" | "jsonc" => icons::JSON,
        "yml" | "yaml" => icons::YAML,
        "toml" => icons::TOML,
        "xml" => icons::XML,
        "md" | "mdx" => icons::MARKDOWN,
        "txt" => icons::TXT,
        "sh" | "bash" | "zsh" | "fish" => icons::SHELL,
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "ico" | "webp" => icons::IMAGE,
        _ => icons::FILE,
    }
}

// Tree drawing characters
pub mod tree {
    pub const PIPE: &str = "│";
    pub const TEE: &str = "├";
    pub const ELBOW: &str = "└";
    pub const SPACE: &str = " ";
}
