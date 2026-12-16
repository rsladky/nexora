//! Noms d'applications et de sites qu'on peut dire seuls pour les ouvrir (« Spotify »).

use crate::text::{compact, similarity};

/// Ressemblance minimale pour un nom dit seul : plus stricte qu'après « ouvre »,
/// pour que « mineur » n'ouvre pas le Minuteur ni « world » Word.
const NAME_SIMILARITY: f64 = 0.9;
/// En dessous de cette longueur (forme compacte), le nom doit être exact.
const MIN_FUZZY_NAME_LEN: usize = 5;

/// Catalogue consulté quand la phrase n'est qu'un nom (« YouTube », « la calculatrice »).
///
/// L'index des applis réellement installées (menu Démarrer, `.desktop`) viendra
/// l'implémenter plus tard ; en attendant `KnownNames::builtin()` sert de catalogue.
pub trait AppCatalog {
    /// Vrai si `spoken` (texte brut de la transcription) désigne une appli ou un site connu.
    fn contains(&self, spoken: &str) -> bool;
}

/// Liste de noms comparés en forme compacte, petites fautes de transcription tolérées
/// (« Painte » -> Paint, « Terminale » -> Terminal).
#[derive(Debug, Clone, Default)]
pub struct KnownNames {
    names: Vec<String>,
}

/// Alias et sites du prototype (`applis.py` : `APPLICATIONS` et `SITES`).
const BUILTIN: &[&str] = &[
    // Applications
    "chrome",
    "google chrome",
    "firefox",
    "edge",
    "bloc notes",
    "bloc note",
    "notepad",
    "calculatrice",
    "calculette",
    "paint",
    "word",
    "excel",
    "powerpoint",
    "outlook",
    "terminal",
    "invite de commande",
    "invite de commandes",
    "explorateur",
    "explorateur de fichiers",
    "mes fichiers",
    "parametres",
    "reglages",
    "gestionnaire des taches",
    "horloge",
    "minuteur",
    "alarme",
    "camera",
    "panneau de configuration",
    // Sites
    "youtube",
    "google",
    "gmail",
    "drive",
    "google drive",
    "maps",
    "google maps",
    "traducteur",
    "google traduction",
    "wikipedia",
    "github",
    "chatgpt",
    "chat gpt",
    "claude",
    "netflix",
    "twitch",
    "amazon",
    "linkedin",
    "instagram",
    "spotify",
    "deezer",
    "discord",
    "whatsapp",
    "leboncoin",
    "le bon coin",
    "meteo",
];

impl KnownNames {
    pub fn new<I, S>(names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let names = names
            .into_iter()
            .map(|n| compact(n.as_ref()))
            .filter(|n| !n.is_empty())
            .collect();
        Self { names }
    }

    /// Applis et sites courants, sans dépendre de ce qui est installé.
    pub fn builtin() -> Self {
        Self::new(BUILTIN)
    }
}

impl AppCatalog for KnownNames {
    fn contains(&self, spoken: &str) -> bool {
        let key = compact(spoken);
        if key.is_empty() {
            return false;
        }
        self.names.contains(&key)
            || (key.len() >= MIN_FUZZY_NAME_LEN
                && self
                    .names
                    .iter()
                    .any(|n| similarity(&key, n) >= NAME_SIMILARITY))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_names_tolerate_small_mistakes_only() {
        let apps = KnownNames::builtin();
        for name in [
            "YouTube.",
            "Bloc-notes",
            "What's App ?",
            "Painte",
            "Chromes",
        ] {
            assert!(apps.contains(name), "{name}");
        }
        for name in ["Mineur", "World", "Bonjour", ""] {
            assert!(!apps.contains(name), "{name}");
        }
    }

    #[test]
    fn custom_catalog() {
        let apps = KnownNames::new(["Visual Studio Code"]);
        assert!(apps.contains("visual studio code"));
        assert!(!apps.contains("Spotify"));
        assert!(!KnownNames::default().contains("Spotify"));
    }
}
