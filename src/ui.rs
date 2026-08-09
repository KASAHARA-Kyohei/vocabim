use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::app::App;

const PRIMARY: Color = Color::Cyan;
const SUCCESS: Color = Color::Green;
const LABEL: Color = Color::Yellow;
const MUTED: Color = Color::DarkGray;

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
    render_card(frame, centered_card(layout[1]), app);
    render_footer(frame, layout[2], app);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let header = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(1), Constraint::Length(14)])
        .split(area);

    frame.render_widget(
        Paragraph::new(Span::styled(
            "vocabim",
            Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD),
        )),
        header[0],
    );
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                app.position().to_string(),
                Style::default().fg(SUCCESS).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" / ", Style::default().fg(MUTED)),
            Span::styled(app.len().to_string(), Style::default().fg(SUCCESS)),
        ]))
        .alignment(Alignment::Right),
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
    frame.render_widget(
        Paragraph::new(Span::styled(
            "QUESTION",
            Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD),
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

    frame.render_widget(
        Paragraph::new(Span::styled(
            "ANSWER",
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

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let answer_action = if app.show_answer() {
        "hide answer"
    } else {
        "show answer"
    };
    let line = Line::from(vec![
        key_span("j/k"),
        description_span(" move"),
        Span::styled("   ", Style::default().fg(MUTED)),
        key_span("Space"),
        description_span(format!(" {answer_action}")),
        Span::styled("   ", Style::default().fg(MUTED)),
        key_span("q"),
        description_span(" quit"),
    ]);
    frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
}

fn key_span(key: &str) -> Span<'static> {
    Span::styled(
        format!("[{key}]"),
        Style::default().fg(LABEL).add_modifier(Modifier::BOLD),
    )
}

fn description_span(description: impl Into<String>) -> Span<'static> {
    Span::styled(description.into(), Style::default().fg(MUTED))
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
    use crate::db::Word;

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
    fn question_screen_shows_progress_state_word_and_key_hints() {
        let app = App::new(vec![word()]);
        let text = rendered_text(&app);

        for expected in [
            "vocabim",
            "1 / 1",
            "QUESTION",
            "attendee",
            "[Space] show answer",
        ] {
            assert!(text.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn answer_screen_shows_all_available_metadata() {
        let mut app = App::new(vec![word()]);
        app.toggle_answer();
        let text = rendered_text(&app);
        let answer = answer_text(&app).to_string();

        assert!(text.contains("ANSWER"));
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
