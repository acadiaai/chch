use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::{App, Mode, Pane};
use crate::git::{DiffLineType, FileStatus};
use crate::theme;

/// Render the entire UI
pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Main layout: content area + status bar
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Content
            Constraint::Length(1), // Status bar
        ])
        .split(area);

    let content_area = main_layout[0];
    let status_area = main_layout[1];

    // Split content: 30% file tree, 70% diff view
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(content_area);

    render_file_tree(frame, app, panes[0]);
    render_diff_view(frame, app, panes[1]);
    render_status_bar(frame, app, status_area);

    // Render help overlay if in help mode
    if app.mode == Mode::Help {
        render_help_overlay(frame, area);
    }
}

/// Render the file tree pane with hierarchical structure
fn render_file_tree(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::FileTree;
    let border_color = if is_focused {
        theme::BORDER_FOCUSED
    } else {
        theme::BORDER_UNFOCUSED
    };

    let file_count = app.files.len();
    let title = format!(
        " Files ({}) {} ",
        file_count,
        if is_focused { "●" } else { "○" }
    );

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    if app.flat_tree.is_empty() {
        // Show error or empty state
        let msg = if let Some(ref err) = app.error_message {
            err.as_str()
        } else {
            "No changed files"
        };
        let content = vec![Line::from(Span::styled(
            format!("  {}", msg),
            Style::default().fg(theme::DIMMED),
        ))];
        let paragraph = Paragraph::new(content);
        frame.render_widget(paragraph, inner_area);
        return;
    }

    // Build tree lines
    let mut lines: Vec<Line> = Vec::new();

    for (idx, item) in app.flat_tree.iter().enumerate() {
        let is_selected = idx == app.selected_idx;

        // Build tree guide prefix
        let mut guide = String::new();
        for &parent_is_last in &item.parent_is_last {
            if parent_is_last {
                guide.push_str("  ");
            } else {
                guide.push_str(&format!("{} ", theme::tree::PIPE));
            }
        }

        // Add branch character for this item
        if item.depth > 0 {
            if item.is_last {
                guide.push_str(&format!("{} ", theme::tree::ELBOW));
            } else {
                guide.push_str(&format!("{} ", theme::tree::TEE));
            }
        }

        // Get color based on status
        let color = if item.is_dir {
            theme::TEXT
        } else {
            match item.status {
                Some(FileStatus::Added) => theme::ADDED,
                Some(FileStatus::Modified) => theme::MODIFIED,
                Some(FileStatus::Deleted) => theme::DELETED,
                Some(FileStatus::Renamed) => theme::MODIFIED,
                None => theme::TEXT,
            }
        };

        // Get icon
        let icon = if item.is_dir {
            if item.expanded {
                theme::icons::DIR_OPEN
            } else {
                theme::icons::DIR_CLOSED
            }
        } else {
            // Status icon
            match item.status {
                Some(FileStatus::Added) => theme::icons::ADDED,
                Some(FileStatus::Modified) => theme::icons::MODIFIED,
                Some(FileStatus::Deleted) => theme::icons::DELETED,
                Some(FileStatus::Renamed) => theme::icons::RENAMED,
                None => " ",
            }
        };

        // Get file type icon (only for files)
        let type_icon = if item.is_dir {
            ""
        } else {
            theme::icon_for_file(&item.path)
        };

        // Build style
        let style = if is_selected {
            Style::default().fg(color).bold()
        } else {
            Style::default().fg(color)
        };

        // Selection indicator
        let sel = if is_selected { "▸" } else { " " };

        // Build the line
        let mut spans = vec![
            Span::styled(sel.to_string(), style),
            Span::styled(guide, Style::default().fg(theme::DIMMED)),
            Span::styled(format!("{} ", icon), Style::default().fg(color)),
        ];

        if !type_icon.is_empty() {
            spans.push(Span::styled(
                format!("{} ", type_icon),
                Style::default().fg(theme::DIMMED),
            ));
        }

        spans.push(Span::styled(item.name.clone(), style));

        lines.push(Line::from(spans));
    }

    // Calculate visible range with scrolling
    let visible_height = inner_area.height as usize;
    let start = app.tree_scroll;
    let end = (start + visible_height).min(lines.len());

    let visible_lines: Vec<Line> = lines[start..end].to_vec();
    let paragraph = Paragraph::new(visible_lines);
    frame.render_widget(paragraph, inner_area);
}

/// Render the diff view pane
fn render_diff_view(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::Diff;
    let border_color = if is_focused {
        theme::BORDER_FOCUSED
    } else {
        theme::BORDER_UNFOCUSED
    };

    // Show current file name in title
    let file_name = app.selected_file_path().unwrap_or("No file selected");

    let title = format!(" {} {} ", file_name, if is_focused { "●" } else { "○" });

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    if app.current_diff.is_empty() {
        let msg = if app
            .flat_tree
            .get(app.selected_idx)
            .map(|item| item.is_dir)
            .unwrap_or(false)
        {
            "Select a file to view diff"
        } else {
            "No diff to display"
        };
        let content = vec![
            Line::from(""),
            Line::from(Span::styled(
                format!("  {}", msg),
                Style::default().fg(theme::DIMMED),
            )),
        ];
        let paragraph = Paragraph::new(content);
        frame.render_widget(paragraph, inner_area);
        return;
    }

    // Build diff lines
    let mut lines: Vec<Line> = Vec::new();

    for diff_line in &app.current_diff {
        let (prefix, style) = match diff_line.line_type {
            DiffLineType::Added => ("+", Style::default().fg(theme::ADDED)),
            DiffLineType::Deleted => ("-", Style::default().fg(theme::DELETED)),
            DiffLineType::Context => (" ", Style::default().fg(theme::TEXT)),
            DiffLineType::Hunk => ("", Style::default().fg(theme::MODIFIED).bold()),
        };

        // Build line number gutter
        let old_no = diff_line
            .old_line_no
            .map(|n| format!("{:4}", n))
            .unwrap_or_else(|| "    ".to_string());
        let new_no = diff_line
            .new_line_no
            .map(|n| format!("{:4}", n))
            .unwrap_or_else(|| "    ".to_string());

        let line = if diff_line.line_type == DiffLineType::Hunk {
            Line::from(Span::styled(&diff_line.content, style))
        } else {
            Line::from(vec![
                Span::styled(old_no, Style::default().fg(theme::DIMMED)),
                Span::styled(" ", Style::default()),
                Span::styled(new_no, Style::default().fg(theme::DIMMED)),
                Span::styled(" │ ", Style::default().fg(theme::DIMMED)),
                Span::styled(prefix, style),
                Span::styled(&diff_line.content, style),
            ])
        };

        lines.push(line);
    }

    // Calculate visible range with scrolling
    let visible_height = inner_area.height as usize;
    let max_scroll = lines.len().saturating_sub(visible_height);
    let scroll = app.diff_scroll.min(max_scroll);
    let end = (scroll + visible_height).min(lines.len());

    let visible_lines: Vec<Line> = lines[scroll..end].to_vec();
    let paragraph = Paragraph::new(visible_lines);
    frame.render_widget(paragraph, inner_area);
}

/// Render the status bar
fn render_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    let mode_style = match app.mode {
        Mode::Normal => Style::default().fg(theme::MODIFIED).bold(),
        Mode::Editing => Style::default().fg(theme::ADDED).bold(),
        Mode::Command => Style::default().fg(theme::DELETED).bold(),
        Mode::Help => Style::default().fg(theme::DIMMED).bold(),
    };

    let (added, modified, deleted) = app.file_stats();

    let status = Line::from(vec![
        Span::styled(format!(" {} ", app.mode_display()), mode_style),
        Span::styled(" │ ", Style::default().fg(theme::DIMMED)),
        Span::styled(&app.base_branch, Style::default().fg(theme::DELETED)),
        Span::styled(" → ", Style::default().fg(theme::DIMMED)),
        Span::styled(&app.head_branch, Style::default().fg(theme::ADDED)),
        Span::styled(" │ ", Style::default().fg(theme::DIMMED)),
        Span::styled(format!("+{}", added), Style::default().fg(theme::ADDED)),
        Span::styled(" ", Style::default()),
        Span::styled(
            format!("~{}", modified),
            Style::default().fg(theme::MODIFIED),
        ),
        Span::styled(" ", Style::default()),
        Span::styled(format!("-{}", deleted), Style::default().fg(theme::DELETED)),
    ]);

    let paragraph = Paragraph::new(status).style(Style::default().bg(theme::BG_DARK));
    frame.render_widget(paragraph, area);
}

/// Render a help overlay
fn render_help_overlay(frame: &mut Frame, area: Rect) {
    // Center the help box
    let width = 60.min(area.width.saturating_sub(4));
    let height = 20.min(area.height.saturating_sub(4));
    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    let help_area = Rect::new(x, y, width, height);

    // Clear background
    let clear = Block::default().style(Style::default().bg(theme::BG_DARK));
    frame.render_widget(clear, help_area);

    let help_text = vec![
        Line::from(Span::styled(
            "Keybindings",
            Style::default().fg(theme::TEXT_BRIGHT).bold(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Navigation",
            Style::default().fg(theme::MODIFIED),
        )),
        Line::from("  j/k        Move up/down"),
        Line::from("  gg/G       Go to top/bottom"),
        Line::from("  Tab        Switch pane"),
        Line::from("  Enter/Space  Expand/collapse"),
        Line::from(""),
        Line::from(Span::styled(
            "Diff View",
            Style::default().fg(theme::MODIFIED),
        )),
        Line::from("  Ctrl+d/u   Scroll down/up"),
        Line::from("  n/N        Next/prev hunk"),
        Line::from("  i          Enter edit mode"),
        Line::from(""),
        Line::from(Span::styled(
            "Actions",
            Style::default().fg(theme::MODIFIED),
        )),
        Line::from("  o          Open in GitHub"),
        Line::from("  r          Refresh"),
        Line::from("  q          Quit"),
        Line::from(""),
        Line::from(Span::styled(
            "Press ? or Esc to close",
            Style::default().fg(theme::DIMMED),
        )),
    ];

    let block = Block::default()
        .title(" Help ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::BORDER_FOCUSED));

    let paragraph = Paragraph::new(help_text).block(block);
    frame.render_widget(paragraph, help_area);
}
