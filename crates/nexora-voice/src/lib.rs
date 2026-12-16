//! Reconnaissance vocale.
//!
//! Pipeline cible : micro (cpal) -> VAD -> `whisper-rs` (FR) -> `parse_intent`.
//! Cette version contient le trait de reconnaissance et le parser d'intentions (FR),
//! porté du prototype Python (`prototypes/voice-python/commandes.py`).

mod apps;
mod parser;
mod text;

pub use apps::{AppCatalog, KnownNames};
pub use parser::{parse_intent, parse_intent_with};

#[derive(Debug, thiserror::Error)]
pub enum VoiceError {
    #[error("micro indisponible : {0}")]
    Microphone(String),
    #[error("modèle introuvable ou invalide : {0}")]
    Model(String),
}

/// Transforme un segment audio (PCM mono 16 kHz) en texte.
pub trait SpeechRecognizer: Send {
    fn transcribe(&mut self, pcm_16khz: &[f32]) -> Result<String, VoiceError>;
}
