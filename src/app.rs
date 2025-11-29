use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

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
    pub base_branch: Option<String>,
    pub head_branch: Option<String>,

    // File tree state
    pub selected_file_idx: usize,
    #[allow(dead_code)]
    pub file_tree_scroll: usize,

    // Diff view state
    pub diff_scroll: usize,
}

impl App {
    pub fn new(base_branch: Option<String>, head_branch: Option<String>) -> Self {
        Self {
            running: true,
            mode: Mode::Normal,
            focused_pane: Pane::FileTree,
            base_branch,
            head_branch,
            selected_file_idx: 0,
            file_tree_scroll: 0,
            diff_scroll: 0,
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
        match key.code {
            // Quit
            KeyCode::Char('q') => self.running = false,

            // Help
            KeyCode::Char('?') => self.mode = Mode::Help,

            // Pane switching
            KeyCode::Tab => {
                self.focused_pane = match self.focused_pane {
                    Pane::FileTree => Pane::Diff,
                    Pane::Diff => Pane::FileTree,
                };
            }

            // Navigation in file tree
            KeyCode::Char('j') | KeyCode::Down => {
                if self.focused_pane == Pane::FileTree {
                    self.selected_file_idx = self.selected_file_idx.saturating_add(1);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if self.focused_pane == Pane::FileTree {
                    self.selected_file_idx = self.selected_file_idx.saturating_sub(1);
                }
            }
            KeyCode::Char('g') => {
                // For gg, we'd need to track if 'g' was pressed before
                // For now, single 'g' goes to top
                if self.focused_pane == Pane::FileTree {
                    self.selected_file_idx = 0;
                }
            }
            KeyCode::Char('G') => {
                if self.focused_pane == Pane::FileTree {
                    // Will be clamped when we have actual files
                    self.selected_file_idx = usize::MAX;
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
}
