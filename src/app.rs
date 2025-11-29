use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::git::{ChangedFile, DiffLine, FileStatus, GitRepo};
use crate::tree::{self, FlatTreeItem, TreeNode};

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

    // Tree state
    pub tree_nodes: Vec<TreeNode>,
    pub flat_tree: Vec<FlatTreeItem>,

    // File tree state
    pub selected_idx: usize,
    pub tree_scroll: usize,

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
            tree_nodes: Vec::new(),
            flat_tree: Vec::new(),
            selected_idx: 0,
            tree_scroll: 0,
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
                        self.files = files.clone();
                        self.tree_nodes = tree::build_tree(&files);
                        self.flat_tree = tree::flatten_tree(&self.tree_nodes);
                        self.error_message = None;
                    }
                    Err(e) => {
                        self.error_message = Some(format!("Failed to get changes: {}", e));
                    }
                }

                self.repo = Some(repo);

                // Load diff for first file if available
                self.load_diff_for_selected();
            }
            Err(e) => {
                self.error_message = Some(format!("Failed to open repo: {}", e));
            }
        }
    }

    /// Rebuild the flat tree from tree nodes
    fn rebuild_flat_tree(&mut self) {
        self.flat_tree = tree::flatten_tree(&self.tree_nodes);
    }

    /// Load diff for the currently selected item (if it's a file)
    fn load_diff_for_selected(&mut self) {
        if let Some(item) = self.flat_tree.get(self.selected_idx)
            && !item.is_dir
        {
            self.load_diff(&item.path.clone());
        }
    }

    /// Load the diff for a specific file
    fn load_diff(&mut self, path: &str) {
        if let Some(repo) = &self.repo {
            match repo.get_file_diff(&self.base_branch, None, path) {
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
        let selected_path = self
            .flat_tree
            .get(self.selected_idx)
            .map(|item| item.path.clone());

        self.load_repo();

        // Try to restore selection
        if let Some(path) = selected_path
            && let Some(idx) = self.flat_tree.iter().position(|item| item.path == path)
        {
            self.selected_idx = idx;
        }
    }

    /// Toggle expand/collapse for the selected directory
    fn toggle_selected(&mut self) {
        if tree::toggle_node(&mut self.tree_nodes, self.selected_idx) {
            self.rebuild_flat_tree();
            // Clamp selection if needed
            if self.selected_idx >= self.flat_tree.len() {
                self.selected_idx = self.flat_tree.len().saturating_sub(1);
            }
        }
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
        let prev_idx = self.selected_idx;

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
                if self.focused_pane == Pane::FileTree && !self.flat_tree.is_empty() {
                    self.selected_idx = (self.selected_idx + 1).min(self.flat_tree.len() - 1);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if self.focused_pane == Pane::FileTree {
                    self.selected_idx = self.selected_idx.saturating_sub(1);
                }
            }
            KeyCode::Char('g') => {
                if self.focused_pane == Pane::FileTree {
                    self.selected_idx = 0;
                }
            }
            KeyCode::Char('G') => {
                if self.focused_pane == Pane::FileTree && !self.flat_tree.is_empty() {
                    self.selected_idx = self.flat_tree.len() - 1;
                }
            }

            // Expand/collapse directories
            KeyCode::Enter | KeyCode::Char(' ') => {
                if self.focused_pane == Pane::FileTree {
                    self.toggle_selected();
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

        // Load diff if selection changed and it's a file
        if self.selected_idx != prev_idx {
            self.load_diff_for_selected();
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

    /// Get the currently selected file path (if a file is selected)
    pub fn selected_file_path(&self) -> Option<&str> {
        self.flat_tree
            .get(self.selected_idx)
            .filter(|item| !item.is_dir)
            .map(|item| item.path.as_str())
    }

    /// Get file stats (added, modified, deleted counts)
    pub fn file_stats(&self) -> (usize, usize, usize) {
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
