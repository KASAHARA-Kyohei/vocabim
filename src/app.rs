use crate::db::Word;

#[derive(Debug)]
pub struct App {
    words: Vec<Word>,
    index: usize,
    show_answer: bool,
}

impl App {
    pub fn new(words: Vec<Word>) -> Self {
        debug_assert!(!words.is_empty());
        Self {
            words,
            index: 0,
            show_answer: false,
        }
    }

    pub fn word(&self) -> &Word {
        &self.words[self.index]
    }

    pub fn show_answer(&self) -> bool {
        self.show_answer
    }

    pub fn position(&self) -> usize {
        self.index + 1
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn next(&mut self) {
        self.index = (self.index + 1) % self.words.len();
        self.show_answer = false;
    }

    pub fn previous(&mut self) {
        self.index = (self.index + self.words.len() - 1) % self.words.len();
        self.show_answer = false;
    }

    pub fn toggle_answer(&mut self) {
        self.show_answer = !self.show_answer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(spelling: &str) -> Word {
        Word {
            notion_id: spelling.to_owned(),
            word: spelling.to_owned(),
            meaning: String::new(),
            part_of_speech: String::new(),
            example: String::new(),
            comment: String::new(),
            importance: String::new(),
            mistake_count: 0,
            perfect: false,
            notion_updated_at: String::new(),
        }
    }

    #[test]
    fn navigation_wraps_and_hides_the_answer() {
        let mut app = App::new(vec![word("first"), word("second")]);
        app.toggle_answer();
        app.next();
        assert_eq!(app.word().word, "second");
        assert!(!app.show_answer());

        app.previous();
        assert_eq!(app.word().word, "first");
        app.previous();
        assert_eq!(app.word().word, "second");
    }

    #[test]
    fn answer_visibility_toggles() {
        let mut app = App::new(vec![word("only")]);
        assert!(!app.show_answer());
        app.toggle_answer();
        assert!(app.show_answer());
    }

    #[test]
    fn position_reports_one_based_progress() {
        let mut app = App::new(vec![word("first"), word("second")]);
        assert_eq!((app.position(), app.len()), (1, 2));

        app.next();
        assert_eq!((app.position(), app.len()), (2, 2));

        app.next();
        assert_eq!((app.position(), app.len()), (1, 2));

        app.previous();
        assert_eq!((app.position(), app.len()), (2, 2));
    }
}
