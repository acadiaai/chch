mod app;
mod git;
mod theme;
mod tree;
mod ui;

use std::io::stdout;
use std::time::Duration;

use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::prelude::*;

use app::App;

/// branchcheck (chch) - A beautiful TUI for comparing git branches
#[derive(Parser, Debug)]
#[command(name = "chch", version, about)]
struct Args {
    /// Base branch to compare against (default: main or master)
    #[arg(short, long)]
    base: Option<String>,

    /// Head branch to compare (default: current branch)
    #[arg(short = 'H', long)]
    head: Option<String>,

    /// Target branch (positional, shorthand for --base)
    #[arg(value_name = "BRANCH")]
    target: Option<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Determine base branch from args
    let base_branch = args.base.or(args.target);

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app = App::new(base_branch, args.head);

    // Run event loop
    let result = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> {
    while app.running {
        terminal.draw(|frame| ui::render(frame, app))?;

        // Poll for events with 100ms timeout
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.handle_key(key);
        }
    }

    Ok(())
}
