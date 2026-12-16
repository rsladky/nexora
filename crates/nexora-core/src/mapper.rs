use crate::types::percent_encode;
use crate::{Action, Config, Event, VoiceIntent};

/// Traduit les événements (gestes/voix) en actions selon la configuration.
/// Gère aussi l'état de pause : en pause, seules `TogglePause`, `Pause` et `Resume` passent.
pub struct Mapper {
    config: Config,
    paused: bool,
}

impl Mapper {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            paused: false,
        }
    }

    pub fn set_config(&mut self, config: Config) {
        self.config = config;
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Retourne l'action à exécuter (si elle existe et n'est pas bloquée par la pause).
    pub fn handle(&mut self, event: Event) -> Option<Action> {
        let action = match event {
            Event::GestureStart(g) => self.config.gestures.get(&g).cloned(),
            // Relâcher un geste ne fait que terminer un glisser (ButtonDown -> ButtonUp).
            Event::GestureEnd(g) => match self.config.gestures.get(&g) {
                Some(Action::ButtonDown { button }) => Some(Action::ButtonUp { button: *button }),
                _ => None,
            },
            Event::Voice(VoiceIntent::Type(text)) => Some(Action::TypeText { text }),
            Event::Voice(VoiceIntent::OpenApp(name)) => Some(Action::OpenApp { name }),
            Event::Voice(VoiceIntent::OpenSite(site)) => Some(Action::OpenUrl {
                url: site_url(&site),
            }),
            Event::Voice(VoiceIntent::Search { query, engine }) => Some(Action::OpenUrl {
                url: engine.url(&query),
            }),
            Event::Voice(intent) => self.config.voice.get(&intent).cloned(),
        }?;

        match action {
            Action::TogglePause => self.paused = !self.paused,
            Action::Pause => self.paused = true,
            Action::Resume => self.paused = false,
            _ if self.paused => return None,
            _ => {}
        }
        Some(action)
    }
}

/// Mots ignorés en tête d'un nom de site : « le site de la SNCF » -> « sncf ».
const SITE_FILLERS: &[&str] = &[
    "le", "la", "les", "l", "un", "une", "des", "du", "de", "d", "sur", "site",
];

/// URL d'un site dit à voix haute : « google point com » -> `https://google.com`,
/// sinon le premier résultat DuckDuckGo (`!ducky`), qui tombe sur le site officiel.
fn site_url(site: &str) -> String {
    let lower = site.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| c.is_whitespace() || matches!(c, '\'' | '’' | ',' | ';' | ':' | '!' | '?'))
        .map(|w| w.trim_matches('.'))
        .filter(|w| !w.is_empty())
        .skip_while(|w| SITE_FILLERS.contains(w))
        .collect();
    let name = words.join(" ");
    if words.contains(&"point") || (words.len() == 1 && name.contains('.')) {
        let host: String = words
            .iter()
            .map(|w| if *w == "point" { "." } else { w })
            .collect();
        return format!("https://{host}");
    }
    format!(
        "https://duckduckgo.com/?q={}",
        percent_encode(&format!("!ducky {name}"))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Gesture, MouseButton, SearchEngine};

    #[test]
    fn pinch_clicks() {
        let mut m = Mapper::new(Config::default());
        assert_eq!(
            m.handle(Event::GestureStart(Gesture::PinchIndex)),
            Some(Action::Click {
                button: MouseButton::Left
            })
        );
    }

    #[test]
    fn fist_drags_then_releases() {
        let mut m = Mapper::new(Config::default());
        assert!(matches!(
            m.handle(Event::GestureStart(Gesture::Fist)),
            Some(Action::ButtonDown { .. })
        ));
        assert!(matches!(
            m.handle(Event::GestureEnd(Gesture::Fist)),
            Some(Action::ButtonUp { .. })
        ));
    }

    #[test]
    fn pause_blocks_actions_until_toggled_back() {
        let mut m = Mapper::new(Config::default());
        m.handle(Event::GestureStart(Gesture::OpenPalm));
        assert!(m.is_paused());
        assert_eq!(m.handle(Event::Voice(VoiceIntent::Copy)), None);
        m.handle(Event::GestureStart(Gesture::OpenPalm));
        assert!(!m.is_paused());
        assert!(m.handle(Event::Voice(VoiceIntent::Copy)).is_some());
    }

    #[test]
    fn dictation_types_text() {
        let mut m = Mapper::new(Config::default());
        assert_eq!(
            m.handle(Event::Voice(VoiceIntent::Type("bonjour".into()))),
            Some(Action::TypeText {
                text: "bonjour".into()
            })
        );
    }

    #[test]
    fn open_app_passes_the_name_to_the_backend() {
        let mut m = Mapper::new(Config::default());
        assert_eq!(
            m.handle(Event::Voice(VoiceIntent::OpenApp("Spotify".into()))),
            Some(Action::OpenApp {
                name: "Spotify".into()
            })
        );
    }

    #[test]
    fn search_builds_an_encoded_url() {
        let mut m = Mapper::new(Config::default());
        let search = |query: &str, engine| {
            Event::Voice(VoiceIntent::Search {
                query: query.into(),
                engine,
            })
        };
        assert_eq!(
            m.handle(search("recette de crêpes", SearchEngine::Google)),
            Some(Action::OpenUrl {
                url: "https://www.google.com/search?q=recette%20de%20cr%C3%AApes".into()
            })
        );
        assert_eq!(
            m.handle(search("chats", SearchEngine::Youtube)),
            Some(Action::OpenUrl {
                url: "https://www.youtube.com/results?search_query=chats".into()
            })
        );
    }

    #[test]
    fn site_urls() {
        assert_eq!(site_url("google point com"), "https://google.com");
        assert_eq!(site_url("wikipedia.org."), "https://wikipedia.org");
        assert_eq!(
            site_url("le site de la SNCF"),
            "https://duckduckgo.com/?q=%21ducky%20sncf"
        );
        assert_eq!(
            site_url("YouTube"),
            "https://duckduckgo.com/?q=%21ducky%20youtube"
        );
    }

    #[test]
    fn voice_pause_and_resume() {
        let mut m = Mapper::new(Config::default());
        assert_eq!(
            m.handle(Event::Voice(VoiceIntent::PauseListening)),
            Some(Action::Pause)
        );
        assert!(m.is_paused());
        assert_eq!(m.handle(Event::Voice(VoiceIntent::Copy)), None);
        // Redire « pause » ne relance pas l'écoute (contrairement à `TogglePause`).
        m.handle(Event::Voice(VoiceIntent::PauseListening));
        assert!(m.is_paused());
        assert_eq!(
            m.handle(Event::Voice(VoiceIntent::ResumeListening)),
            Some(Action::Resume)
        );
        assert!(!m.is_paused());
        assert!(m.handle(Event::Voice(VoiceIntent::Copy)).is_some());
    }
}
