use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{Action, Gesture, Key, MouseButton, VoiceIntent};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("configuration invalide : {0}")]
    Parse(#[from] toml::de::Error),
    #[error("sérialisation impossible : {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// Configuration utilisateur : mapping personnalisable gestes/voix -> actions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub gestures: HashMap<Gesture, Action>,
    pub voice: HashMap<VoiceIntent, Action>,
}

impl Config {
    pub fn from_toml(s: &str) -> Result<Self, ConfigError> {
        Ok(toml::from_str(s)?)
    }

    pub fn to_toml(&self) -> Result<String, ConfigError> {
        Ok(toml::to_string_pretty(self)?)
    }
}

fn shortcut(keys: &[Key]) -> Action {
    Action::Shortcut {
        keys: keys.to_vec(),
    }
}

/// Commande qui verrouille la session (Win+L ne peut pas être simulé sous Windows).
fn lock_command() -> String {
    if cfg!(windows) {
        "rundll32.exe user32.dll,LockWorkStation".into()
    } else {
        "loginctl lock-session".into()
    }
}

fn default_voice() -> HashMap<VoiceIntent, Action> {
    use Key as K;
    use VoiceIntent as V;
    let ctrl = |c| shortcut(&[K::Ctrl, K::Char(c)]);
    let key = |k| shortcut(&[k]);
    let meta = |k| shortcut(&[K::Meta, k]);
    HashMap::from([
        // Édition
        (V::Copy, ctrl('c')),
        (V::Paste, ctrl('v')),
        (V::Cut, ctrl('x')),
        (V::Undo, ctrl('z')),
        (V::Redo, ctrl('y')),
        (V::SelectAll, ctrl('a')),
        (V::Save, ctrl('s')),
        (V::Find, ctrl('f')),
        (V::NewFile, ctrl('n')),
        (V::OpenFile, ctrl('o')),
        (V::Print, ctrl('p')),
        (V::Bold, ctrl('b')),
        (V::Italic, ctrl('i')),
        (V::Underline, ctrl('u')),
        (V::ClipboardHistory, meta(K::Char('v'))),
        // Touches
        (V::Enter, key(K::Enter)),
        (V::Escape, key(K::Escape)),
        (V::Space, key(K::Space)),
        (V::Tab, key(K::Tab)),
        (V::Delete, key(K::Delete)),
        (V::Backspace, key(K::Backspace)),
        (V::ArrowUp, key(K::Up)),
        (V::ArrowDown, key(K::Down)),
        (V::ArrowLeft, key(K::Left)),
        (V::ArrowRight, key(K::Right)),
        (V::Home, key(K::Home)),
        (V::End, key(K::End)),
        (V::ScrollUp, Action::Scroll { dy: 5 }),
        (V::ScrollDown, Action::Scroll { dy: -5 }),
        (
            V::RightClick,
            Action::Click {
                button: MouseButton::Right,
            },
        ),
        // Navigateur
        (
            V::OpenBrowser,
            Action::OpenUrl {
                url: "https://www.google.com".into(),
            },
        ),
        (V::NewTab, ctrl('t')),
        (V::CloseTab, ctrl('w')),
        (V::ReopenTab, shortcut(&[K::Ctrl, K::Shift, K::Char('t')])),
        (V::NextTab, shortcut(&[K::Ctrl, K::Tab])),
        (V::PreviousTab, shortcut(&[K::Ctrl, K::Shift, K::Tab])),
        (V::Back, shortcut(&[K::Alt, K::Left])),
        (V::Forward, shortcut(&[K::Alt, K::Right])),
        (V::Refresh, key(K::F(5))),
        (V::ZoomIn, shortcut(&[K::Ctrl, K::NumpadAdd])),
        (V::ZoomOut, shortcut(&[K::Ctrl, K::NumpadSubtract])),
        (V::Fullscreen, key(K::F(11))),
        // Fenêtres et système
        (V::CloseWindow, shortcut(&[K::Alt, K::F(4)])),
        (V::SwitchWindow, shortcut(&[K::Alt, K::Tab])),
        (V::Maximize, meta(K::Up)),
        (V::Minimize, meta(K::Down)),
        (V::SnapLeft, meta(K::Left)),
        (V::SnapRight, meta(K::Right)),
        (V::ShowDesktop, meta(K::Char('d'))),
        (V::StartMenu, key(K::Meta)),
        (V::FileExplorer, meta(K::Char('e'))),
        (V::Settings, meta(K::Char('i'))),
        (V::TaskManager, shortcut(&[K::Ctrl, K::Shift, K::Escape])),
        (
            V::Lock,
            Action::Launch {
                command: lock_command(),
            },
        ),
        (V::Screenshot, key(K::PrintScreen)),
        // Son et musique
        (V::VolumeUp, key(K::VolumeUp)),
        (V::VolumeDown, key(K::VolumeDown)),
        (V::Mute, key(K::VolumeMute)),
        (V::PlayPause, key(K::PlayPause)),
        (V::NextTrack, key(K::NextTrack)),
        (V::PreviousTrack, key(K::PreviousTrack)),
        // Présentation
        (V::StartSlideshow, key(K::F(5))),
        (V::NextSlide, key(K::Right)),
        (V::PreviousSlide, key(K::Left)),
        (V::EndSlideshow, key(K::Escape)),
        (V::BlackScreen, key(K::Char('b'))),
        // Écoute
        (V::PauseListening, Action::Pause),
        (V::ResumeListening, Action::Resume),
    ])
}

impl Default for Config {
    fn default() -> Self {
        let gestures = HashMap::from([
            (
                Gesture::PinchIndex,
                Action::Click {
                    button: MouseButton::Left,
                },
            ),
            (
                Gesture::PinchMiddle,
                Action::Click {
                    button: MouseButton::Right,
                },
            ),
            (
                Gesture::Fist,
                Action::ButtonDown {
                    button: MouseButton::Left,
                },
            ),
            (Gesture::OpenPalm, Action::TogglePause),
        ]);
        let voice = default_voice();
        Self { gestures, voice }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_simple_voice_intent_has_a_default_action() {
        let voice = Config::default().voice;
        for intent in VoiceIntent::SIMPLE {
            assert!(voice.contains_key(intent), "{intent:?} sans action");
        }
        assert_eq!(voice.len(), VoiceIntent::SIMPLE.len());
    }

    #[test]
    fn toml_roundtrip() {
        let cfg = Config::default();
        let parsed = Config::from_toml(&cfg.to_toml().unwrap()).unwrap();
        assert_eq!(cfg, parsed);
    }
}
