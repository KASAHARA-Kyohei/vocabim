mod app;
mod db;
mod notion;
mod ui;

use std::{env, io};

use anyhow::{Context, Result, bail};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{
    app::{App, Rating, SessionPhase},
    db::Word,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("エラー: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => run_review(),
        [command] if command == "sync" => run_sync(),
        _ => bail!("使い方: vocabim [sync]"),
    }
}

fn run_sync() -> Result<()> {
    let words = notion::fetch_words()?;
    let path = db::database_path()?;
    let mut connection = db::open(&path)?;
    db::upsert_words(&mut connection, &words)?;
    println!("{}件の単語を同期しました: {}", words.len(), path.display());
    Ok(())
}

fn run_review() -> Result<()> {
    let path = db::database_path()?;
    let connection = db::open(&path)?;
    let words = db::load_words(&connection)?;

    if words.is_empty() {
        bail!("単語が0件です。先に `vocabim sync` を実行してください。");
    }

    run_tui(words)
}

fn run_tui(words: Vec<Word>) -> Result<()> {
    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).context("ターミナルを初期化できませんでした")?;

    enable_raw_mode().context("ターミナルのraw modeを有効化できませんでした")?;

    if let Err(error) = execute!(terminal.backend_mut(), EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(error).context("alternate screenを開始できませんでした");
    }

    let result = tui_event_loop(&mut terminal, words);
    let cleanup_result = restore_terminal(&mut terminal);

    result?;
    cleanup_result
}

fn tui_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    words: Vec<Word>,
) -> Result<()> {
    let mut app = App::new_shuffled(words);

    loop {
        terminal
            .draw(|frame| ui::render(frame, &app))
            .context("画面を描画できませんでした")?;

        if let Event::Key(key) = event::read().context("キー入力を取得できませんでした")?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('j') => app.next(),
                KeyCode::Char('k') => app.previous(),
                KeyCode::Char(' ') => app.toggle_answer(),
                KeyCode::Char('1') => {
                    app.rate(Rating::Again);
                }
                KeyCode::Char('2') => {
                    app.rate(Rating::Hard);
                }
                KeyCode::Char('3') => {
                    app.rate(Rating::GotIt);
                }
                KeyCode::Char('f') => {
                    app.finish();
                }
                KeyCode::Char('v') => {
                    app.start_review();
                }
                KeyCode::Char('r') if app.phase() == SessionPhase::Complete => app.restart(),
                KeyCode::Char('q') => return Ok(()),
                _ => {}
            }
        }
    }
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let show_cursor_result = terminal
        .show_cursor()
        .context("カーソルを復元できませんでした");
    let screen_result = execute!(terminal.backend_mut(), LeaveAlternateScreen)
        .context("alternate screenを終了できませんでした");
    let raw_mode_result = disable_raw_mode().context("ターミナルのraw modeを解除できませんでした");

    show_cursor_result?;
    screen_result?;
    raw_mode_result
}
