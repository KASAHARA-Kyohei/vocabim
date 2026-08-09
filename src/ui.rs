use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(3)])
        .split(frame.area());
    let word = app.word();

    let body = if app.show_answer() {
        let mut answer = format!("{}\n\n{}", word.word, word.meaning);
        if !word.part_of_speech.is_empty() {
            answer.push_str(&format!("\n{}", word.part_of_speech));
        }
        if !word.example.is_empty() {
            answer.push_str(&format!("\n\nExample:\n{}", word.example));
        }
        answer
    } else {
        word.word.clone()
    };

    frame.render_widget(
        Paragraph::new(body)
            .block(Block::default().borders(Borders::ALL).title(" vocabim "))
            .alignment(if app.show_answer() {
                Alignment::Left
            } else {
                Alignment::Center
            })
            .style(Style::default().add_modifier(Modifier::BOLD))
            .wrap(Wrap { trim: false }),
        chunks[0],
    );

    let help = if app.show_answer() {
        "[j/k: move] [Space: hide answer] [q: quit]"
    } else {
        "[j/k: move] [Space: show answer] [q: quit]"
    };
    frame.render_widget(Paragraph::new(help).alignment(Alignment::Center), chunks[1]);
}
