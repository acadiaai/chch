# branchcheck - Claude Code Guidelines

## Project Overview
A Rust TUI for comparing git branches with JetBrains-style split view and inline vim editing.

## Tech Stack
- **TUI**: ratatui 0.28 + crossterm
- **Git**: git2 crate (libgit2 bindings)
- **Editor**: tui-textarea with custom vim keybindings
- **Highlighting**: syntect
- **CLI**: clap

## Architecture

### App Modes
```rust
enum AppMode {
    Normal,           // Navigating file tree / diff
    Editing,          // Vim-style editing in diff pane
    Command(String),  // Typing :w, :q, etc.
    Help,             // Help overlay
}
```

### Key Files
- `app.rs` - Central state, all key handling routes through here
- `git.rs` - All git2 operations isolated here for testability
- `editor.rs` - Wraps tui-textarea, handles vim mode state
- `theme.rs` - All colors/icons in one place, easy to tweak

## Development Workflow

### Testing with tmux
```bash
# Run the app in a tmux session
tmux new-session -d -s branchcheck 'cargo run -- main'

# Send keys to test
tmux send-keys -t branchcheck 'j'
tmux send-keys -t branchcheck 'i'
tmux send-keys -t branchcheck ':wq' Enter

# Capture output
tmux capture-pane -t branchcheck -p
```

### Building
```bash
cargo build              # Debug build
cargo build --release    # Release build (much faster syntect)
cargo run -- main        # Run comparing against 'main' branch
cargo run -- develop     # Run comparing against 'develop' branch
```

## Design Decisions

1. **NerdFonts assumed** - No ASCII fallback, keeps code simple
2. **Default to 'main'** - Error with helpful message if not found
3. **Flat file structure** - 8 files, no nested modules
4. **Sync git ops** - No async complexity, git2 is fast enough
5. **Old lines read-only** - In edit mode, deleted lines are dimmed and skipped

## Key Patterns

### Event Loop
```rust
while app.running {
    terminal.draw(|f| ui::render(f, &app))?;
    if event::poll(Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            app.handle_key(key);
        }
    }
}
```

### Diff Recomputation
When user saves in edit mode:
1. Write file to disk
2. Call `git.get_file_diff()` to recompute
3. Update `app.current_diff`
4. Re-render shows updated diff

## Common Tasks

### Add a new keybinding
1. Add to `app.rs` `handle_key()` match arm
2. Update help text in `ui.rs` help overlay
3. Update PLAN.md keybinding reference

### Add a new NerdFont icon
1. Add constant to `theme.rs` `icons` module
2. Use in `ui.rs` file tree rendering

### Change colors
All colors in `theme.rs` `colors` module. Use RGB for consistency.
