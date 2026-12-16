use serde::{Deserialize, Serialize};

/// Gestes de la main reconnus par `nexora-vision`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gesture {
    /// Index levé : le curseur suit le bout de l'index.
    Point,
    /// Pincement pouce-index.
    PinchIndex,
    /// Pincement pouce-majeur.
    PinchMiddle,
    /// Deux doigts levés (scroll selon le mouvement vertical).
    TwoFingers,
    /// Poing fermé (glisser-déposer tant qu'il est maintenu).
    Fist,
    /// Paume ouverte (pause / reprise du suivi).
    OpenPalm,
}

/// Intentions vocales produites par le parser de `nexora-voice`.
///
/// Les variantes sans donnée sont des commandes simples, associées à une `Action`
/// dans `Config::voice`. Celles avec un argument (dictée, appli, site, recherche)
/// sont traduites directement par le `Mapper`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceIntent {
    // --- Édition ---
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
    SelectAll,
    Save,
    /// Recherche dans la page (Ctrl+F).
    Find,
    NewFile,
    OpenFile,
    Print,
    Bold,
    Italic,
    Underline,
    ClipboardHistory,
    // --- Touches ---
    Enter,
    Escape,
    Space,
    Tab,
    Delete,
    Backspace,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    ScrollUp,
    ScrollDown,
    RightClick,
    // --- Navigateur ---
    OpenBrowser,
    NewTab,
    CloseTab,
    ReopenTab,
    NextTab,
    PreviousTab,
    Back,
    Forward,
    Refresh,
    ZoomIn,
    ZoomOut,
    Fullscreen,
    // --- Fenêtres et système ---
    CloseWindow,
    SwitchWindow,
    Maximize,
    Minimize,
    SnapLeft,
    SnapRight,
    ShowDesktop,
    StartMenu,
    FileExplorer,
    Settings,
    TaskManager,
    Lock,
    Screenshot,
    // --- Son et musique ---
    VolumeUp,
    VolumeDown,
    Mute,
    PlayPause,
    NextTrack,
    PreviousTrack,
    // --- Présentation ---
    StartSlideshow,
    NextSlide,
    PreviousSlide,
    EndSlideshow,
    BlackScreen,
    // --- Écoute ---
    /// Met Nexora en pause (« arrête l'écoute »).
    PauseListening,
    /// Reprend après une pause (« reprends l'écoute »).
    ResumeListening,
    // --- Commandes avec argument ---
    /// Dictée : tape le texte tel quel.
    Type(String),
    /// Ouvre une application par son nom (« ouvre Spotify »).
    OpenApp(String),
    /// Ouvre un site (« va sur YouTube »).
    OpenSite(String),
    /// Recherche sur internet (« cherche recette de crêpes [sur YouTube] »).
    Search {
        query: String,
        engine: SearchEngine,
    },
}

impl VoiceIntent {
    /// Toutes les commandes simples (sans argument), dans l'ordre de déclaration.
    pub const SIMPLE: &'static [VoiceIntent] = &[
        Self::Copy,
        Self::Paste,
        Self::Cut,
        Self::Undo,
        Self::Redo,
        Self::SelectAll,
        Self::Save,
        Self::Find,
        Self::NewFile,
        Self::OpenFile,
        Self::Print,
        Self::Bold,
        Self::Italic,
        Self::Underline,
        Self::ClipboardHistory,
        Self::Enter,
        Self::Escape,
        Self::Space,
        Self::Tab,
        Self::Delete,
        Self::Backspace,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::ArrowLeft,
        Self::ArrowRight,
        Self::Home,
        Self::End,
        Self::ScrollUp,
        Self::ScrollDown,
        Self::RightClick,
        Self::OpenBrowser,
        Self::NewTab,
        Self::CloseTab,
        Self::ReopenTab,
        Self::NextTab,
        Self::PreviousTab,
        Self::Back,
        Self::Forward,
        Self::Refresh,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Fullscreen,
        Self::CloseWindow,
        Self::SwitchWindow,
        Self::Maximize,
        Self::Minimize,
        Self::SnapLeft,
        Self::SnapRight,
        Self::ShowDesktop,
        Self::StartMenu,
        Self::FileExplorer,
        Self::Settings,
        Self::TaskManager,
        Self::Lock,
        Self::Screenshot,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::Mute,
        Self::PlayPause,
        Self::NextTrack,
        Self::PreviousTrack,
        Self::StartSlideshow,
        Self::NextSlide,
        Self::PreviousSlide,
        Self::EndSlideshow,
        Self::BlackScreen,
        Self::PauseListening,
        Self::ResumeListening,
    ];
}

/// Moteur utilisé par `VoiceIntent::Search` (« … sur YouTube »).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    #[default]
    Google,
    Youtube,
    Wikipedia,
    Amazon,
    Maps,
    Images,
}

impl SearchEngine {
    /// URL de recherche pour `query` (encodée).
    pub fn url(self, query: &str) -> String {
        let base = match self {
            Self::Google => "https://www.google.com/search?q=",
            Self::Youtube => "https://www.youtube.com/results?search_query=",
            Self::Wikipedia => "https://fr.wikipedia.org/w/index.php?search=",
            Self::Amazon => "https://www.amazon.fr/s?k=",
            Self::Maps => "https://www.google.com/maps/search/",
            Self::Images => "https://www.google.com/search?tbm=isch&q=",
        };
        format!("{base}{}", percent_encode(query))
    }
}

/// Encode une chaîne pour une URL (tout sauf `A-Z a-z 0-9 - _ . ~`).
pub(crate) fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    Ctrl,
    Shift,
    Alt,
    Meta,
    Tab,
    Enter,
    Escape,
    Space,
    Delete,
    Backspace,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    /// Touche de fonction F1..F12.
    F(u8),
    /// `+` du pavé numérique (zoom, indépendant de la disposition AZERTY/QWERTY).
    NumpadAdd,
    /// `-` du pavé numérique.
    NumpadSubtract,
    Char(char),
    VolumeUp,
    VolumeDown,
    VolumeMute,
    PlayPause,
    NextTrack,
    PreviousTrack,
    PrintScreen,
}

/// Action système à exécuter par un `InputBackend`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    /// Déplacement absolu normalisé (0.0..=1.0 sur l'écran).
    MoveCursor {
        x: f32,
        y: f32,
    },
    Click {
        button: MouseButton,
    },
    ButtonDown {
        button: MouseButton,
    },
    ButtonUp {
        button: MouseButton,
    },
    Scroll {
        dy: i32,
    },
    /// Raccourci : touches maintenues puis relâchées dans l'ordre inverse.
    Shortcut {
        keys: Vec<Key>,
    },
    TypeText {
        text: String,
    },
    /// Lance une commande (ex. navigateur).
    Launch {
        command: String,
    },
    /// Ouvre une application par son nom (résolution faite par le backend).
    OpenApp {
        name: String,
    },
    /// Ouvre une URL dans le navigateur par défaut.
    OpenUrl {
        url: String,
    },
    TogglePause,
    /// Met en pause (sans effet si déjà en pause).
    Pause,
    /// Reprend (sans effet si pas en pause).
    Resume,
}

/// Événement entrant dans le `Mapper`.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    GestureStart(Gesture),
    GestureEnd(Gesture),
    Voice(VoiceIntent),
}
