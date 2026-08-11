use rand::{Rng, seq::SliceRandom};

use crate::db::Word;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again,
    Hard,
    GotIt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPhase {
    Main,
    Retry,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rank {
    S,
    A,
    B,
    C,
}

impl Rank {
    pub fn label(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
        }
    }

    fn from_initial_points(points: usize, maximum: usize) -> Self {
        let percentage = points.saturating_mul(100) / maximum.max(1);
        match percentage {
            90.. => Self::S,
            75..=89 => Self::A,
            60..=74 => Self::B,
            _ => Self::C,
        }
    }
}

#[derive(Debug, Default)]
pub struct SessionStats {
    score: usize,
    combo: usize,
    max_combo: usize,
    got_it: usize,
    hard: usize,
    again: usize,
    recovered: usize,
}

impl SessionStats {
    pub fn score(&self) -> usize {
        self.score
    }

    pub fn combo(&self) -> usize {
        self.combo
    }

    pub fn max_combo(&self) -> usize {
        self.max_combo
    }

    pub fn got_it(&self) -> usize {
        self.got_it
    }

    pub fn hard(&self) -> usize {
        self.hard
    }

    pub fn again(&self) -> usize {
        self.again
    }

    pub fn recovered(&self) -> usize {
        self.recovered
    }

    fn record_initial(&mut self, rating: Rating) {
        match rating {
            Rating::Again => self.again += 1,
            Rating::Hard => self.hard += 1,
            Rating::GotIt => self.got_it += 1,
        }
    }

    fn apply_score(&mut self, rating: Rating) {
        match rating {
            Rating::Again => self.combo = 0,
            Rating::Hard => {
                self.score += 5;
                self.combo = 0;
            }
            Rating::GotIt => {
                self.combo += 1;
                let combo_bonus = self.combo.saturating_sub(1).min(5);
                self.score += 10 + combo_bonus;
                self.max_combo = self.max_combo.max(self.combo);
            }
        }
    }
}

#[derive(Debug)]
pub struct App {
    all_words: Vec<Word>,
    words: Vec<Word>,
    retry_words: Vec<Word>,
    index: usize,
    total_words: usize,
    completed_main: usize,
    show_answer: bool,
    phase: SessionPhase,
    stats: SessionStats,
}

impl App {
    pub fn new(words: Vec<Word>) -> Self {
        debug_assert!(!words.is_empty());
        let total_words = words.len();
        Self {
            all_words: words.clone(),
            words,
            retry_words: Vec::new(),
            index: 0,
            total_words,
            completed_main: 0,
            show_answer: false,
            phase: SessionPhase::Main,
            stats: SessionStats::default(),
        }
    }

    pub fn new_shuffled(words: Vec<Word>) -> Self {
        Self::new_shuffled_with_rng(words, &mut rand::rng())
    }

    fn new_shuffled_with_rng<R: Rng + ?Sized>(mut words: Vec<Word>, rng: &mut R) -> Self {
        words.shuffle(rng);
        Self::new(words)
    }

    pub fn word(&self) -> &Word {
        debug_assert_ne!(self.phase, SessionPhase::Complete);
        &self.words[self.index]
    }

    pub fn show_answer(&self) -> bool {
        self.show_answer
    }

    pub fn completed(&self) -> usize {
        self.completed_main
    }

    pub fn len(&self) -> usize {
        self.total_words
    }

    pub fn phase(&self) -> SessionPhase {
        self.phase
    }

    pub fn stats(&self) -> &SessionStats {
        &self.stats
    }

    pub fn retry_remaining(&self) -> usize {
        if self.phase == SessionPhase::Retry {
            self.words.len()
        } else {
            0
        }
    }

    pub fn can_review(&self) -> bool {
        self.phase == SessionPhase::Complete && !self.retry_words.is_empty()
    }

    pub fn rank(&self) -> Rank {
        let initial_points = self.stats.got_it * 10 + self.stats.hard * 5;
        Rank::from_initial_points(initial_points, self.completed_main * 10)
    }

    pub fn next(&mut self) {
        if self.phase == SessionPhase::Complete {
            return;
        }
        self.index = (self.index + 1) % self.words.len();
        self.show_answer = false;
    }

    pub fn previous(&mut self) {
        if self.phase == SessionPhase::Complete {
            return;
        }
        self.index = (self.index + self.words.len() - 1) % self.words.len();
        self.show_answer = false;
    }

    pub fn toggle_answer(&mut self) {
        if self.phase != SessionPhase::Complete {
            self.show_answer = !self.show_answer;
        }
    }

    pub fn rate(&mut self, rating: Rating) -> bool {
        if !self.show_answer || self.phase == SessionPhase::Complete {
            return false;
        }

        let rated_word = self.words.remove(self.index);
        self.show_answer = false;
        match self.phase {
            SessionPhase::Main => {
                self.stats.apply_score(rating);
                self.completed_main += 1;
                self.stats.record_initial(rating);
                if rating != Rating::GotIt {
                    self.retry_words.push(rated_word);
                }
            }
            SessionPhase::Retry => {
                if rating == Rating::GotIt {
                    self.stats.recovered += 1;
                } else {
                    self.words.push(rated_word);
                    if self.index == self.words.len() - 1 {
                        self.index = 0;
                    }
                }
            }
            SessionPhase::Complete => unreachable!(),
        }

        self.advance_after_rating();
        true
    }

    pub fn restart(&mut self) {
        self.restart_with_rng(&mut rand::rng());
    }

    pub fn finish(&mut self) -> bool {
        if self.phase == SessionPhase::Complete {
            return false;
        }

        if self.phase == SessionPhase::Retry {
            self.retry_words = std::mem::take(&mut self.words);
        } else {
            self.words.clear();
        }
        self.index = 0;
        self.show_answer = false;
        self.phase = SessionPhase::Complete;
        self.stats.combo = 0;
        true
    }

    pub fn start_review(&mut self) -> bool {
        if !self.can_review() {
            return false;
        }

        self.words = std::mem::take(&mut self.retry_words);
        self.index = 0;
        self.show_answer = false;
        self.phase = SessionPhase::Retry;
        self.stats.combo = 0;
        true
    }

    fn restart_with_rng<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        let mut words = self.all_words.clone();
        words.shuffle(rng);
        *self = Self::new(words);
    }

    fn advance_after_rating(&mut self) {
        if !self.words.is_empty() {
            if self.index == self.words.len() {
                self.index = 0;
            }
            return;
        }

        if self.phase == SessionPhase::Main && !self.retry_words.is_empty() {
            self.words = std::mem::take(&mut self.retry_words);
            self.index = 0;
            self.phase = SessionPhase::Retry;
            self.stats.combo = 0;
        } else {
            self.index = 0;
            self.phase = SessionPhase::Complete;
        }
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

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

    fn reveal_and_rate(app: &mut App, rating: Rating) {
        app.toggle_answer();
        assert!(app.rate(rating));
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
    fn rating_requires_the_answer_to_be_visible() {
        let mut app = App::new(vec![word("only")]);
        assert!(!app.rate(Rating::GotIt));
        assert_eq!(app.stats().score(), 0);
        assert_eq!(app.phase(), SessionPhase::Main);
    }

    #[test]
    fn scoring_applies_combo_bonus_and_resets_on_hard() {
        let mut app = App::new(vec![word("one"), word("two"), word("three")]);
        reveal_and_rate(&mut app, Rating::GotIt);
        assert_eq!((app.stats().score(), app.stats().combo()), (10, 1));

        reveal_and_rate(&mut app, Rating::GotIt);
        assert_eq!((app.stats().score(), app.stats().combo()), (21, 2));

        reveal_and_rate(&mut app, Rating::Hard);
        assert_eq!((app.stats().score(), app.stats().combo()), (26, 0));
        assert_eq!(app.stats().max_combo(), 2);
        assert_eq!(app.phase(), SessionPhase::Retry);
    }

    #[test]
    fn combo_bonus_is_capped_at_five_points() {
        let mut app = App::new((0..8).map(|index| word(&index.to_string())).collect());
        for _ in 0..8 {
            reveal_and_rate(&mut app, Rating::GotIt);
        }
        assert_eq!(app.stats().score(), 105);
        assert_eq!(app.stats().max_combo(), 8);
    }

    #[test]
    fn again_and_hard_words_are_retried_until_got_it() {
        let mut app = App::new(vec![word("again"), word("hard")]);
        reveal_and_rate(&mut app, Rating::Again);
        reveal_and_rate(&mut app, Rating::Hard);

        assert_eq!(app.phase(), SessionPhase::Retry);
        assert_eq!(app.word().word, "again");
        assert_eq!(app.retry_remaining(), 2);
        assert_eq!(app.stats().combo(), 0);

        reveal_and_rate(&mut app, Rating::Hard);
        assert_eq!(app.word().word, "hard");
        assert_eq!(app.retry_remaining(), 2);
        assert_eq!(app.stats().score(), 5);
        assert_eq!(app.completed(), 2);

        reveal_and_rate(&mut app, Rating::GotIt);
        assert_eq!(app.phase(), SessionPhase::Retry);
        assert_eq!(app.retry_remaining(), 1);
        assert_eq!(app.word().word, "again");

        reveal_and_rate(&mut app, Rating::GotIt);
        assert_eq!(app.phase(), SessionPhase::Complete);
        assert_eq!(app.stats().recovered(), 2);
        assert_eq!(app.stats().score(), 5);
        assert_eq!(
            (
                app.stats().again(),
                app.stats().hard(),
                app.stats().got_it()
            ),
            (1, 1, 0)
        );
    }

    #[test]
    fn retry_again_requeues_the_same_word_until_got_it() {
        let mut app = App::new(vec![word("again")]);
        reveal_and_rate(&mut app, Rating::Again);
        assert_eq!(app.phase(), SessionPhase::Retry);

        reveal_and_rate(&mut app, Rating::Again);
        assert_eq!(app.phase(), SessionPhase::Retry);
        assert_eq!(app.stats().recovered(), 0);

        reveal_and_rate(&mut app, Rating::GotIt);
        assert_eq!(app.phase(), SessionPhase::Complete);
        assert_eq!(app.stats().recovered(), 1);
    }

    #[test]
    fn rank_uses_only_initial_base_points() {
        assert_eq!(Rank::from_initial_points(90, 100), Rank::S);
        assert_eq!(Rank::from_initial_points(89, 100), Rank::A);
        assert_eq!(Rank::from_initial_points(75, 100), Rank::A);
        assert_eq!(Rank::from_initial_points(74, 100), Rank::B);
        assert_eq!(Rank::from_initial_points(60, 100), Rank::B);
        assert_eq!(Rank::from_initial_points(59, 100), Rank::C);
    }

    #[test]
    fn finish_during_main_shows_results_for_answered_words_only() {
        let mut app = App::new(vec![word("one"), word("two"), word("three")]);
        reveal_and_rate(&mut app, Rating::GotIt);

        assert!(app.finish());
        assert_eq!(app.phase(), SessionPhase::Complete);
        assert_eq!(app.completed(), 1);
        assert_eq!(app.rank(), Rank::S);
        assert!(!app.show_answer());
        assert!(!app.can_review());
    }

    #[test]
    fn finish_during_main_keeps_only_rated_review_candidates() {
        let mut app = App::new(vec![word("again"), word("unanswered")]);
        reveal_and_rate(&mut app, Rating::Again);

        assert!(app.finish());
        assert!(app.can_review());
        assert!(app.start_review());
        assert_eq!(app.phase(), SessionPhase::Retry);
        assert_eq!(app.retry_remaining(), 1);
        assert_eq!(app.word().word, "again");
        assert_eq!(app.completed(), 1);
    }

    #[test]
    fn finish_during_retry_keeps_remaining_words_for_resume() {
        let mut app = App::new(vec![word("again")]);
        reveal_and_rate(&mut app, Rating::Again);
        assert_eq!(app.phase(), SessionPhase::Retry);

        assert!(app.finish());
        assert_eq!(app.phase(), SessionPhase::Complete);
        assert!(app.can_review());
        assert!(app.start_review());
        assert_eq!(app.phase(), SessionPhase::Retry);
        assert_eq!(app.word().word, "again");
        assert_eq!(app.retry_remaining(), 1);

        reveal_and_rate(&mut app, Rating::GotIt);
        assert_eq!(app.phase(), SessionPhase::Complete);
        assert!(!app.can_review());
        assert_eq!(app.completed(), 1);
        assert!(!app.finish());
    }

    #[test]
    fn finish_before_answering_has_c_rank() {
        let mut app = App::new(vec![word("one"), word("two")]);

        assert!(app.finish());
        assert_eq!(app.completed(), 0);
        assert_eq!(app.rank(), Rank::C);
        assert!(!app.start_review());
    }

    #[test]
    fn restart_resets_session_and_shuffles_all_words() {
        let mut app = App::new(vec![word("a"), word("b"), word("c"), word("d")]);
        reveal_and_rate(&mut app, Rating::GotIt);
        let mut rng = StdRng::seed_from_u64(42);
        app.restart_with_rng(&mut rng);

        assert_eq!(app.phase(), SessionPhase::Main);
        assert_eq!(app.completed(), 0);
        assert_eq!(app.stats().score(), 0);
        assert_eq!(app.len(), 4);
        assert_eq!(app.words.len(), 4);
    }

    #[test]
    fn shuffled_app_preserves_all_words_in_random_order() {
        let words = vec![
            word("alpha"),
            word("bravo"),
            word("charlie"),
            word("delta"),
            word("echo"),
            word("foxtrot"),
        ];
        let original = words
            .iter()
            .map(|word| word.word.clone())
            .collect::<Vec<_>>();
        let mut rng = StdRng::seed_from_u64(42);

        let app = App::new_shuffled_with_rng(words, &mut rng);
        let shuffled = app
            .words
            .iter()
            .map(|word| word.word.clone())
            .collect::<Vec<_>>();

        assert_ne!(shuffled, original);
        let mut sorted = shuffled;
        sorted.sort();
        assert_eq!(sorted, original);
    }
}
