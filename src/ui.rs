use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::{App, Mode, Pane};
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

/// Render the file tree pane
fn render_file_tree(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::FileTree;
    let border_color = if is_focused {
        theme::BORDER_FOCUSED
    } else {
        theme::BORDER_UNFOCUSED
    };

    let title = format!(" Files {} ", if is_focused { "●" } else { "○" });

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    // Placeholder content
    let content = vec![
        Line::from(Span::styled(
            "  No files loaded yet",
            Style::default().fg(theme::DIMMED),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  (Phase 2 will add git integration)",
            Style::default().fg(theme::DIMMED),
        )),
    ];

    let paragraph = Paragraph::new(content).block(block);
    frame.render_widget(paragraph, area);
}

/// Render the diff view pane
fn render_diff_view(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::Diff;
    let border_color = if is_focused {
        theme::BORDER_FOCUSED
    } else {
        theme::BORDER_UNFOCUSED
    };

    let title = format!(" Diff {} ", if is_focused { "●" } else { "○" });

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    // Placeholder content
    let content = vec![
        Line::from(""),
        Line::from(Span::styled(
            "  Select a file to view diff",
            Style::default().fg(theme::DIMMED),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  Use j/k to navigate files",
            Style::default().fg(theme::DIMMED),
        )),
        Line::from(Span::styled(
            "  Press Tab to switch panes",
            Style::default().fg(theme::DIMMED),
        )),
        Line::from(Span::styled(
            "  Press ? for help",
            Style::default().fg(theme::DIMMED),
        )),
        Line::from(Span::styled(
            "  Press q to quit",
            Style::default().fg(theme::DIMMED),
        )),
    ];

    let paragraph = Paragraph::new(content).block(block);
    frame.render_widget(paragraph, area);
}

/// Render the status bar
fn render_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    let base = app.base_branch.as_deref().unwrap_or("main");
    let head = app.head_branch.as_deref().unwrap_or("HEAD");

    let mode_style = match app.mode {
        Mode::Normal => Style::default().fg(theme::MODIFIED).bold(),
        Mode::Editing => Style::default().fg(theme::ADDED).bold(),
        Mode::Command => Style::default().fg(theme::DELETED).bold(),
        Mode::Help => Style::default().fg(theme::DIMMED).bold(),
    };

    let status = Line::from(vec![
        Span::styled(format!(" {} ", app.mode_display()), mode_style),
        Span::styled(" │ ", Style::default().fg(theme::DIMMED)),
        Span::styled(base, Style::default().fg(theme::DELETED)),
        Span::styled(" → ", Style::default().fg(theme::DIMMED)),
        Span::styled(head, Style::default().fg(theme::ADDED)),
        Span::styled(" │ ", Style::default().fg(theme::DIMMED)),
        Span::styled("branchcheck", Style::default().fg(theme::DIMMED)),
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
        Line::from("  Enter      Expand/collapse"),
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
