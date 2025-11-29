use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::git::{ChangedFile, DiffLine, GitRepo};

/// Which pane is currently focused
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    FileTree,
    Diff,
}

/// Application mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Editing,
    Command,
    Help,
}

/// Main application state
pub struct App {
    pub running: bool,
    pub mode: Mode,
    pub focused_pane: Pane,
    pub base_branch: String,
    pub head_branch: String,

    // Git state
    pub repo: Option<GitRepo>,
    pub files: Vec<ChangedFile>,
    pub current_diff: Vec<DiffLine>,
    pub error_message: Option<String>,

    // File tree state
    pub selected_file_idx: usize,
    pub file_tree_scroll: usize,

    // Diff view state
    pub diff_scroll: usize,
}

impl App {
    pub fn new(base_branch: Option<String>, head_branch: Option<String>) -> Self {
        let mut app = Self {
            running: true,
            mode: Mode::Normal,
            focused_pane: Pane::FileTree,
            base_branch: base_branch.unwrap_or_else(|| "main".to_string()),
            head_branch: head_branch.unwrap_or_else(|| "HEAD".to_string()),
            repo: None,
            files: Vec::new(),
            current_diff: Vec::new(),
            error_message: None,
            selected_file_idx: 0,
            file_tree_scroll: 0,
            diff_scroll: 0,
        };

        app.load_repo();
        app
    }

    /// Load the git repository and file list
    pub fn load_repo(&mut self) {
        match GitRepo::open(None) {
            Ok(repo) => {
                // Get default base branch if needed
                if self.base_branch == "main"
                    && let Ok(default) = repo.default_base_branch()
                {
                    self.base_branch = default;
                }

                // Get current branch for head if HEAD
                if self.head_branch == "HEAD"
                    && let Ok(current) = repo.current_branch()
                {
                    self.head_branch = current;
                }

                // Load changed files
                match repo.get_changed_files(&self.base_branch, None) {
                    Ok(files) => {
                        self.files = files;
                        self.error_message = None;
                    }
                    Err(e) => {
                        self.error_message = Some(format!("Failed to get changes: {}", e));
                    }
                }

                self.repo = Some(repo);

                // Load diff for first file if available
                if !self.files.is_empty() {
                    self.load_current_diff();
                }
            }
            Err(e) => {
                self.error_message = Some(format!("Failed to open repo: {}", e));
            }
        }
    }

    /// Load the diff for the currently selected file
    pub fn load_current_diff(&mut self) {
        if let Some(repo) = &self.repo
            && let Some(file) = self.files.get(self.selected_file_idx)
        {
            match repo.get_file_diff(&self.base_branch, None, &file.path) {
                Ok(diff) => {
                    self.current_diff = diff;
                    self.diff_scroll = 0;
                }
                Err(e) => {
                    self.error_message = Some(format!("Failed to get diff: {}", e));
                    self.current_diff.clear();
                }
            }
        }
    }

    /// Refresh the file list and diff
    pub fn refresh(&mut self) {
        self.load_repo();
    }

    /// Handle a key press event
    pub fn handle_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Normal => self.handle_normal_mode(key),
            Mode::Editing => self.handle_editing_mode(key),
            Mode::Command => self.handle_command_mode(key),
            Mode::Help => self.handle_help_mode(key),
        }
    }

    fn handle_normal_mode(&mut self, key: KeyEvent) {
        let prev_idx = self.selected_file_idx;

        match key.code {
            // Quit
            KeyCode::Char('q') => self.running = false,

            // Help
            KeyCode::Char('?') => self.mode = Mode::Help,

            // Refresh
            KeyCode::Char('r') => self.refresh(),

            // Pane switching
            KeyCode::Tab => {
                self.focused_pane = match self.focused_pane {
                    Pane::FileTree => Pane::Diff,
                    Pane::Diff => Pane::FileTree,
                };
            }

            // Navigation in file tree
            KeyCode::Char('j') | KeyCode::Down => {
                if self.focused_pane == Pane::FileTree && !self.files.is_empty() {
                    self.selected_file_idx = (self.selected_file_idx + 1).min(self.files.len() - 1);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if self.focused_pane == Pane::FileTree {
                    self.selected_file_idx = self.selected_file_idx.saturating_sub(1);
                }
            }
            KeyCode::Char('g') => {
                if self.focused_pane == Pane::FileTree {
                    self.selected_file_idx = 0;
                }
            }
            KeyCode::Char('G') => {
                if self.focused_pane == Pane::FileTree && !self.files.is_empty() {
                    self.selected_file_idx = self.files.len() - 1;
                }
            }

            // Scrolling in diff view
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if self.focused_pane == Pane::Diff {
                    self.diff_scroll = self.diff_scroll.saturating_add(10);
                }
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if self.focused_pane == Pane::Diff {
                    self.diff_scroll = self.diff_scroll.saturating_sub(10);
                }
            }

            // Enter edit mode
            KeyCode::Char('i') => {
                if self.focused_pane == Pane::Diff {
                    self.mode = Mode::Editing;
                }
            }

            _ => {}
        }

        // Load diff if selection changed
        if self.selected_file_idx != prev_idx {
            self.load_current_diff();
        }
    }

    fn handle_editing_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Char(':') => self.mode = Mode::Command,
            _ => {
                // Will be handled by editor in Phase 5
            }
        }
    }

    fn handle_command_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Enter => {
                // Will handle :w, :q, :wq in Phase 5
                self.mode = Mode::Normal;
            }
            _ => {}
        }
    }

    fn handle_help_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => {
                self.mode = Mode::Normal;
            }
            _ => {}
        }
    }

    /// Get display name for current mode
    pub fn mode_display(&self) -> &'static str {
        match self.mode {
            Mode::Normal => "NORMAL",
            Mode::Editing => "INSERT",
            Mode::Command => "COMMAND",
            Mode::Help => "HELP",
        }
    }

    /// Get file stats (added, modified, deleted counts)
    pub fn file_stats(&self) -> (usize, usize, usize) {
        use crate::git::FileStatus;
        let added = self
            .files
            .iter()
            .filter(|f| f.status == FileStatus::Added)
            .count();
        let modified = self
            .files
            .iter()
            .filter(|f| f.status == FileStatus::Modified)
            .count();
        let deleted = self
            .files
            .iter()
            .filter(|f| f.status == FileStatus::Deleted)
            .count();
        (added, modified, deleted)
    }
}
