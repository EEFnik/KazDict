use crate::db::Card;

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    Menu,
    LevelSelect,
    ModeSelect,
    Study,
    Grade,
    Stats,
    Quit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StudyMode {
    KazToRu,
    KazToEn,
    RuToKaz,
    EnToKaz,
    KazToTranscript,
}

impl StudyMode {
    pub fn all() -> Vec<StudyMode> {
        vec![
            StudyMode::KazToRu,
            StudyMode::KazToEn,
            StudyMode::RuToKaz,
            StudyMode::EnToKaz,
            StudyMode::KazToTranscript,
        ]
    }

    pub fn label(&self) -> &str {
        match self {
            StudyMode::KazToRu => "Kazakh → Russian",
            StudyMode::KazToEn => "Kazakh → English",
            StudyMode::RuToKaz => "Russian → Kazakh",
            StudyMode::EnToKaz => "English → Kazakh",
            StudyMode::KazToTranscript => "Kazakh → Transcript",
        }
    }

    pub fn prompt<'a>(&self, card: &'a Card) -> &'a str {
        match self {
            StudyMode::KazToRu => &card.word.kazakh,
            StudyMode::KazToEn => &card.word.kazakh,
            StudyMode::RuToKaz => &card.word.russian,
            StudyMode::EnToKaz => &card.word.english,
            StudyMode::KazToTranscript => &card.word.kazakh,
        }
    }

    pub fn answer<'a>(&self, card: &'a Card) -> &'a str {
        match self {
            StudyMode::KazToRu => &card.word.russian,
            StudyMode::KazToEn => &card.word.english,
            StudyMode::RuToKaz => &card.word.kazakh,
            StudyMode::EnToKaz => &card.word.kazakh,
            StudyMode::KazToTranscript => &card.word.kaz_transcript,
        }
    }

    pub fn hint<'a>(&self, card: &'a Card) -> Option<&'a str> {
        match self {
            StudyMode::KazToRu => Some(&card.word.kaz_transcript),
            StudyMode::KazToEn => Some(&card.word.kaz_transcript),
            StudyMode::RuToKaz => Some(&card.word.rus_transcript),
            StudyMode::EnToKaz => Some(&card.word.eng_transcript),
            StudyMode::KazToTranscript => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuItem {
    Study,
    Stats,
    Quit,
}

impl MenuItem {
    pub fn all() -> Vec<MenuItem> {
        vec![MenuItem::Study, MenuItem::Stats, MenuItem::Quit]
    }

    pub fn label(&self) -> &str {
        match self {
            MenuItem::Study => "Study / Review Cards",
            MenuItem::Stats => "Stats & Progress",
            MenuItem::Quit => "Quit",
        }
    }
}

pub struct AppState {
    pub screen: Screen,
    pub cursor: usize,

    pub mode: StudyMode,
    pub levels: Vec<u8>,

    // Study session
    pub queue: Vec<Card>,
    pub current: usize,
    pub input: String,
    pub show_answer: bool,
    pub last_grade: Option<u8>,

    pub session_correct: usize,
    pub session_total: usize,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            screen: Screen::Menu,
            cursor: 0,
            mode: StudyMode::KazToRu,
            levels: vec![],
            queue: vec![],
            current: 0,
            input: String::new(),
            show_answer: false,
            last_grade: None,
            session_correct: 0,
            session_total: 0,
        }
    }

    pub fn current_card(&self) -> Option<&Card> {
        self.queue.get(self.current)
    }

    pub fn is_session_done(&self) -> bool {
        self.current >= self.queue.len()
    }

    pub fn reset_input(&mut self) {
        self.input.clear();
        self.show_answer = false;
        self.last_grade = None;
    }

    pub fn next_card(&mut self) {
        self.current += 1;
        self.reset_input();
    }

    pub fn check_answer(&self) -> bool {
        let card = match self.current_card() {
            Some(c) => c,
            None => return false,
        };
        let expected = self.mode.answer(card).trim().to_lowercase();
        let given = self.input.trim().to_lowercase();
        given == expected
    }
}
