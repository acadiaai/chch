# branchcheck (`chch`) - Implementation Plan

A beautiful Rust TUI for comparing git branches with inline editing.

## Phase 1: Skeleton
- [x] 1.1 Create `Cargo.toml` with all dependencies
- [x] 1.2 Create `src/main.rs` - terminal setup, event loop, quit on 'q'
- [x] 1.3 Create `src/theme.rs` - NerdFont icons and color palette
- [x] 1.4 Create `src/ui.rs` - split pane layout (30/70)
- [x] 1.5 Create `src/app.rs` - basic App struct with running state

**Milestone**: See split panes, press q to quit

## Phase 2: Git Integration
- [ ] 2.1 Create `src/git.rs` - `get_changed_files()` function
- [ ] 2.2 Add `get_file_diff()` function to git.rs
- [ ] 2.3 Update `app.rs` - load repo, base/head branches, file list
- [ ] 2.4 Wire file list to left pane rendering
- [ ] 2.5 Handle CLI args (base branch, --repo flag)

**Milestone**: See actual changed files from repo

## Phase 3: Navigation
- [ ] 3.1 Add j/k navigation in file tree
- [ ] 3.2 Add Tab to switch pane focus
- [ ] 3.3 Load diff when file is selected
- [ ] 3.4 Render diff with +/- line coloring
- [ ] 3.5 Add gg/G for top/bottom navigation

**Milestone**: Navigate files, see diffs update

## Phase 4: Tree Structure
- [ ] 4.1 Build hierarchical FileTree from flat paths
- [ ] 4.2 Add expand/collapse with Enter/Space
- [ ] 4.3 Render tree guide characters (│├└)
- [ ] 4.4 Add NerdFont file type icons
- [ ] 4.5 Color-code by status (green A, blue M, red D)

**Milestone**: Proper tree navigation with icons

## Phase 5: Inline Editor
- [ ] 5.1 Create `src/editor.rs` - wrap tui-textarea
- [ ] 5.2 Implement vim normal mode (h/j/k/l, w/b, 0/$, dd, yy, p)
- [ ] 5.3 Implement vim insert mode (i/a/o/O, Esc)
- [ ] 5.4 Implement command mode (:w, :q, :wq)
- [ ] 5.5 Handle mode switching (i to enter edit, Esc/:q to exit)
- [ ] 5.6 On :w - save file, recompute diff, re-render
- [ ] 5.7 Show old/deleted lines as read-only (dimmed, cursor skips)

**Milestone**: Edit files inline, diff updates live

## Phase 6: Polish
- [ ] 6.1 Create `src/highlight.rs` - syntect wrapper
- [ ] 6.2 Apply syntax highlighting to diff view
- [ ] 6.3 Add hunk navigation (n/N)
- [ ] 6.4 Add chunk vs whole file toggle (c)
- [ ] 6.5 Add line numbers in gutter
- [ ] 6.6 Add status bar (branch names, file stats)
- [ ] 6.7 Add visual mode indicator (NORMAL/INSERT/COMMAND)

**Milestone**: Beautiful, syntax-highlighted diffs

## Phase 7: GitHub & Finishing
- [ ] 7.1 Create `src/github.rs` - detect remote, build URLs
- [ ] 7.2 Implement 'o' to open file in GitHub
- [ ] 7.3 Implement 'O' to open in PR view
- [ ] 7.4 Add help overlay (?)
- [ ] 7.5 Handle empty diff state
- [ ] 7.6 Handle binary files
- [ ] 7.7 Add large file warning (>5000 lines)
- [ ] 7.8 Error handling UI (show errors gracefully)

**Milestone**: Ship-ready v1

---

## Quick Reference

### Keybindings
```
Navigation:       j/k ↑/↓  |  gg/G  |  Tab (switch pane)  |  Enter/Space (expand)
Diff View:        Ctrl+d/u (scroll)  |  n/N (hunks)  |  c (chunk toggle)  |  i (edit)
Edit Mode:        vim keys  |  :w (save)  |  :q (exit)  |  :wq (both)
Actions:          o (GitHub)  |  r (refresh)  |  ? (help)  |  q (quit)
```

### File Structure
```
src/
├── main.rs      # Entry, CLI, event loop
├── app.rs       # State, modes, key handling
├── ui.rs        # Layout, rendering
├── git.rs       # Diff computation
├── editor.rs    # Vim-style editor
├── highlight.rs # Syntax highlighting
├── theme.rs     # Colors, icons
└── github.rs    # GitHub integration
```
