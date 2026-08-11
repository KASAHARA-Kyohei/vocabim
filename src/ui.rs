use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::app::{App, SessionPhase};

const PRIMARY: Color = Color::Cyan;
const SUCCESS: Color = Color::Green;
const LABEL: Color = Color::Yellow;
const MUTED: Color = Color::DarkGray;
const DANGER: Color = Color::Red;

pub fn render(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(frame.area());

    render_header(frame, layout[0], app);
    let card = centered_card(layout[1]);
    if app.phase() == SessionPhase::Complete {
        render_results(frame, card, app);
    } else {
        render_card(frame, card, app);
    }
    render_footer(frame, layout[2], app);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let header = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(8), Constraint::Min(1)])
        .split(area);

    frame.render_widget(
        Paragraph::new(Span::styled(
            "vocabim",
            Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD),
        )),
        header[0],
    );
    let mut status = vec![
        Span::styled("DONE ", Style::default().fg(MUTED)),
        Span::styled(
            app.completed().to_string(),
            Style::default().fg(SUCCESS).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" / ", Style::default().fg(MUTED)),
        Span::styled(app.len().to_string(), Style::default().fg(SUCCESS)),
        Span::styled("   SCORE ", Style::default().fg(MUTED)),
        Span::styled(
            app.stats().score().to_string(),
            Style::default().fg(LABEL).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   COMBO x", Style::default().fg(MUTED)),
        Span::styled(
            app.stats().combo().to_string(),
            Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD),
        ),
    ];
    if app.phase() == SessionPhase::Retry {
        status.extend([
            Span::styled("   REVIEW ", Style::default().fg(MUTED)),
            Span::styled(
                app.retry_remaining().to_string(),
                Style::default().fg(LABEL).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" left", Style::default().fg(MUTED)),
        ]);
    }
    frame.render_widget(
        Paragraph::new(Line::from(status)).alignment(Alignment::Right),
        header[1],
    );
}

fn render_card(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(MUTED));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.show_answer() {
        render_answer(frame, inner, app);
    } else {
        render_question(frame, inner, app);
    }
}

fn render_question(frame: &mut Frame, area: Rect, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(area);
    let (state, color) = match app.phase() {
        SessionPhase::Main => ("QUESTION", PRIMARY),
        SessionPhase::Retry => ("RETRY QUESTION", LABEL),
        SessionPhase::Complete => unreachable!(),
    };

    frame.render_widget(
        Paragraph::new(Span::styled(
            state,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        layout[0],
    );
    frame.render_widget(
        Paragraph::new(Span::styled(
            app.word().word.clone(),
            Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: false }),
        layout[1],
    );
}

fn render_answer(frame: &mut Frame, area: Rect, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Min(1),
        ])
        .split(area);
    let word = app.word();
    let state = if app.phase() == SessionPhase::Retry {
        "RETRY ANSWER"
    } else {
        "ANSWER"
    };

    frame.render_widget(
        Paragraph::new(Span::styled(
            state,
            Style::default().fg(SUCCESS).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        layout[0],
    );
    frame.render_widget(
        Paragraph::new(Span::styled(
            word.word.clone(),
            Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        layout[1],
    );
    frame.render_widget(
        Paragraph::new(answer_text(app))
            .wrap(Wrap { trim: false })
            .alignment(Alignment::Left),
        layout[2],
    );
}

fn answer_text(app: &App) -> Text<'static> {
    let word = app.word();
    let mut lines = vec![Line::from(Span::styled(
        word.meaning.clone(),
        Style::default().add_modifier(Modifier::BOLD),
    ))];

    if !word.part_of_speech.is_empty() {
        lines.push(labelled_line("品詞", &word.part_of_speech));
    }
    if !word.importance.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("【重要度: {}】", word.importance),
            Style::default().fg(LABEL).add_modifier(Modifier::BOLD),
        )));
    }
    if !word.example.is_empty() {
        lines.push(Line::default());
        lines.push(labelled_line("Example", &word.example));
    }
    if !word.comment.is_empty() {
        lines.push(Line::default());
        lines.push(labelled_line("Comment", &word.comment));
    }

    Text::from(lines)
}

fn labelled_line(label: &str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{label}: "),
            Style::default().fg(LABEL).add_modifier(Modifier::BOLD),
        ),
        Span::raw(value.to_owned()),
    ])
}

fn render_results(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(SUCCESS));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(results_text(app))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: false }),
        inner,
    );
}

fn results_text(app: &App) -> Text<'static> {
    let stats = app.stats();
    let result_line = |label: &str, value: String| {
        Line::from(vec![
            Span::styled(format!("{label:<12}"), Style::default().fg(MUTED)),
            Span::styled(value, Style::default().add_modifier(Modifier::BOLD)),
        ])
        .alignment(Alignment::Center)
    };

    Text::from(vec![
        Line::from(Span::styled(
            "SESSION COMPLETE",
            Style::default().fg(SUCCESS).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        Line::default(),
        result_line("Rank", app.rank().label().to_owned()),
        result_line("Score", stats.score().to_string()),
        result_line("Answered", format!("{} / {}", app.completed(), app.len())),
        result_line("Got it", stats.got_it().to_string()),
        result_line("Hard", stats.hard().to_string()),
        result_line("Again", stats.again().to_string()),
        result_line("Recovered", stats.recovered().to_string()),
        result_line("Max combo", stats.max_combo().to_string()),
    ])
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let line = match (app.phase(), app.show_answer()) {
        (SessionPhase::Complete, _) => {
            let mut spans = Vec::new();
            if app.can_review() {
                spans.extend([key_span("v"), description_span(" review"), separator()]);
            }
            spans.extend([
                key_span("r"),
                description_span(" new session"),
                separator(),
                key_span("q"),
                description_span(" quit"),
            ]);
            Line::from(spans)
        }
        (_, true) => Line::from(vec![
            colored_key_span("1", DANGER),
            description_span(" Again"),
            separator(),
            colored_key_span("2", LABEL),
            description_span(" Hard"),
            separator(),
            colored_key_span("3", SUCCESS),
            description_span(" Got it"),
            separator(),
            key_span("j/k"),
            description_span(" move"),
            separator(),
            key_span("f"),
            description_span(" finish"),
            separator(),
            key_span("q"),
            description_span(" quit"),
        ]),
        (_, false) => Line::from(vec![
            key_span("j/k"),
            description_span(" move"),
            separator(),
            key_span("Space"),
            description_span(" show answer"),
            separator(),
            key_span("f"),
            description_span(" finish"),
            separator(),
            key_span("q"),
            description_span(" quit"),
        ]),
    };
    frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
}

fn key_span(key: &str) -> Span<'static> {
    colored_key_span(key, LABEL)
}

fn colored_key_span(key: &str, color: Color) -> Span<'static> {
    Span::styled(
        format!("[{key}]"),
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )
}

fn description_span(description: impl Into<String>) -> Span<'static> {
    Span::styled(description.into(), Style::default().fg(MUTED))
}

fn separator() -> Span<'static> {
    Span::styled("   ", Style::default().fg(MUTED))
}

fn centered_card(area: Rect) -> Rect {
    let width = area.width.saturating_sub(2).min(76);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width),
            Constraint::Fill(1),
        ])
        .split(area)[1]
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;
    use crate::{app::Rating, db::Word};

    fn word() -> Word {
        Word {
            notion_id: "1".to_owned(),
            word: "attendee".to_owned(),
            meaning: "出席者、参加者".to_owned(),
            part_of_speech: "名詞".to_owned(),
            example: "Conference attendees must register.".to_owned(),
            comment: "会議やイベントの文脈で使う".to_owned(),
            importance: "高".to_owned(),
            mistake_count: 0,
            perfect: false,
            notion_updated_at: String::new(),
        }
    }

    fn rendered_terminal(app: &App) -> Terminal<TestBackend> {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, app)).unwrap();
        terminal
    }

    fn rendered_text(app: &App) -> String {
        rendered_terminal(app)
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    #[test]
    fn question_screen_shows_session_status_word_and_key_hints() {
        let app = App::new(vec![word()]);
        let text = rendered_text(&app);

        for expected in [
            "vocabim",
            "DONE 0 / 1",
            "SCORE 0",
            "COMBO x0",
            "QUESTION",
            "attendee",
            "[Space] show answer",
            "[f] finish",
        ] {
            assert!(text.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn answer_screen_shows_metadata_and_rating_keys() {
        let mut app = App::new(vec![word()]);
        app.toggle_answer();
        let text = rendered_text(&app);
        let answer = answer_text(&app).to_string();

        assert!(text.contains("ANSWER"));
        assert!(text.contains("[1] Again"));
        assert!(text.contains("[2] Hard"));
        assert!(text.contains("[3] Got it"));
        assert!(text.contains("[f] finish"));
        for expected in [
            "出席者、参加者",
            "品詞: 名詞",
            "【重要度: 高】",
            "Example: Conference attendees must register.",
            "Comment: 会議やイベントの文脈で使う",
        ] {
            assert!(answer.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn empty_optional_metadata_is_not_rendered() {
        let mut item = word();
        item.part_of_speech.clear();
        item.importance.clear();
        item.example.clear();
        item.comment.clear();
        let mut app = App::new(vec![item]);
        app.toggle_answer();
        let text = rendered_text(&app);

        assert!(!text.contains("品詞:"));
        assert!(!text.contains("重要度:"));
        assert!(!text.contains("Example:"));
        assert!(!text.contains("Comment:"));
    }

    #[test]
    fn retry_screen_is_distinct_from_main_round() {
        let mut app = App::new(vec![word()]);
        app.toggle_answer();
        app.rate(Rating::Again);

        assert_eq!(app.phase(), SessionPhase::Retry);
        let text = rendered_text(&app);
        assert!(text.contains("RETRY QUESTION"));
        assert!(text.contains("REVIEW 1 left"));
    }

    #[test]
    fn result_screen_shows_breakdown_and_restart_hint() {
        let mut app = App::new(vec![word()]);
        app.toggle_answer();
        app.rate(Rating::GotIt);
        let text = rendered_text(&app);
        let results = results_text(&app).to_string();

        assert!(text.contains("SESSION COMPLETE"));
        assert!(text.contains("[r] new session"));
        assert!(!text.contains("[v] review"));
        for expected in [
            "Rank        S",
            "Score       10",
            "Answered    1 / 1",
            "Got it      1",
            "Max combo   1",
        ] {
            assert!(results.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn result_screen_offers_review_for_again_or_hard_words() {
        let mut app = App::new(vec![word(), word()]);
        app.toggle_answer();
        app.rate(Rating::Hard);
        app.finish();

        let text = rendered_text(&app);
        assert!(text.contains("SESSION COMPLETE"));
        assert!(text.contains("[v] review"));
    }

    #[test]
    fn early_finish_shows_partial_result_count() {
        let mut app = App::new(vec![word(), word()]);
        app.toggle_answer();
        app.rate(Rating::GotIt);
        app.finish();

        let text = rendered_text(&app);
        let results = results_text(&app).to_string();
        assert!(text.contains("SESSION COMPLETE"));
        assert!(results.contains("Answered    1 / 2"));
        assert!(results.contains("Rank        S"));
    }

    #[test]
    fn uses_ansi_styles_for_primary_and_answer_state() {
        let question = App::new(vec![word()]);
        let question_terminal = rendered_terminal(&question);
        assert!(
            question_terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .any(|cell| cell.symbol() == "v" && cell.fg == PRIMARY)
        );

        let mut answer = App::new(vec![word()]);
        answer.toggle_answer();
        let answer_terminal = rendered_terminal(&answer);
        assert!(
            answer_terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .any(|cell| cell.symbol() == "A" && cell.fg == SUCCESS)
        );
    }
}
