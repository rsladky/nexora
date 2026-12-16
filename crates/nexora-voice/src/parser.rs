//! Parser de commandes vocales en français (port de `commandes.py` du prototype).
//!
//! Ordre d'analyse d'une transcription :
//! 1. on enlève les hésitations du début (« euh, bon, ») et le préfixe « Nexora » ;
//! 2. commande à argument si la phrase commence par un mot-clé
//!    (« ouvre Spotify », « va sur YouTube », « cherche … », « écris … ») ;
//! 3. sinon, phrase courte (4 mots max) : phrase exacte la plus longue, puis nom
//!    d'appli dit seul, puis correspondance approchée ;
//! 4. si rien ne correspond, on réessaie avec le début de la phrase seul
//!    (« Enregistre, fais d'accord. » -> « Enregistre »).

use std::sync::OnceLock;

use nexora_core::{SearchEngine, VoiceIntent};

use crate::apps::{AppCatalog, KnownNames};
use crate::text::{normalize, similarity, without_fillers};

/// Une commande est une phrase COURTE : au-delà, c'est quelqu'un qui parle.
const MAX_WORDS: usize = 4;
/// Les commandes à argument (dictée, recherche) peuvent être longues.
const MAX_ARGUMENT_WORDS: usize = 25;
/// « Visual Studio Code » : un nom d'appli dit seul l'ouvre.
const MAX_NAME_WORDS: usize = 3;
/// Ressemblance minimale pour un mot mal reconnu (« coppier » -> copier).
const MIN_SIMILARITY: f64 = 0.8;
/// Les phrases plus courtes (« fin », « bas », « gras ») doivent être exactes,
/// sinon « fini » déclencherait « fin ».
const MIN_FUZZY_LEN: usize = 5;

use VoiceIntent as V;

/// Ce qu'on peut dire -> commande simple. Phrases déjà normalisées (sans accents).
const PHRASES: &[(VoiceIntent, &[&str])] = &[
    // --- Édition ---
    (V::Copy, &["copier", "copie", "copy"]),
    (V::Paste, &["coller", "colle", "paste"]),
    (V::Cut, &["couper", "coupe"]),
    (V::Undo, &["annuler", "annule"]),
    (V::Redo, &["retablir", "retablis", "refaire"]),
    (
        V::SelectAll,
        &["tout selectionner", "selectionne tout", "selectionner tout"],
    ),
    (
        V::Save,
        &["enregistrer", "enregistre", "sauvegarder", "sauvegarde"],
    ),
    (V::Find, &["rechercher", "recherche", "chercher"]),
    (
        V::NewFile,
        &["nouveau", "nouveau fichier", "nouveau document"],
    ),
    (V::OpenFile, &["ouvrir", "ouvre", "ouvrir un fichier"]),
    (V::Print, &["imprimer", "imprime"]),
    (V::Bold, &["gras", "en gras", "mettre en gras"]),
    (V::Italic, &["italique", "en italique"]),
    (V::Underline, &["souligner", "souligne"]),
    (
        V::ClipboardHistory,
        &[
            "presse papier",
            "presse papiers",
            "historique du presse papier",
        ],
    ),
    // --- Touches ---
    (V::Enter, &["entree", "valider", "valide"]),
    (V::Escape, &["echap", "echappe", "escape"]),
    (V::Space, &["espace"]),
    (V::Tab, &["tabulation", "tab"]),
    (V::Delete, &["supprimer", "supprime"]),
    (V::Backspace, &["effacer", "efface", "retour arriere"]),
    (V::ArrowUp, &["haut", "fleche du haut", "fleche haut"]),
    (V::ArrowDown, &["bas", "fleche du bas", "fleche bas"]),
    (
        V::ArrowLeft,
        &["gauche", "fleche gauche", "fleche de gauche"],
    ),
    (
        V::ArrowRight,
        &["droite", "fleche droite", "fleche de droite"],
    ),
    (V::Home, &["debut", "debut de ligne"]),
    (V::End, &["fin", "fin de ligne"]),
    (
        V::ScrollUp,
        &[
            "monter",
            "monte",
            "remonter",
            "remonte",
            "defile vers le haut",
        ],
    ),
    (
        V::ScrollDown,
        &["descendre", "descends", "descend", "defile vers le bas"],
    ),
    (V::RightClick, &["clic droit", "clique droit"]),
    // --- Navigateur ---
    (V::OpenBrowser, &["navigateur", "ouvre le navigateur"]),
    (V::NewTab, &["nouvel onglet", "nouvelle page"]),
    (
        V::CloseTab,
        &["fermer l'onglet", "ferme l'onglet", "fermer onglet"],
    ),
    (
        V::ReopenTab,
        &["rouvrir l'onglet", "rouvre l'onglet", "rouvrir onglet"],
    ),
    (V::NextTab, &["onglet suivant"]),
    (V::PreviousTab, &["onglet precedent"]),
    (V::Back, &["page precedente", "precedent", "retour"]),
    (V::Forward, &["page suivante"]),
    (
        V::Refresh,
        &[
            "actualiser",
            "actualise",
            "rafraichir",
            "recharger",
            "recharge",
        ],
    ),
    (V::ZoomIn, &["zoomer", "zoom", "zoom avant"]),
    (V::ZoomOut, &["dezoomer", "dezoom", "zoom arriere"]),
    (V::Fullscreen, &["plein ecran"]),
    // --- Fenêtres et système ---
    (
        V::CloseWindow,
        &["fermer la fenetre", "ferme la fenetre", "fermer fenetre"],
    ),
    (
        V::SwitchWindow,
        &[
            "changer de fenetre",
            "change de fenetre",
            "fenetre suivante",
        ],
    ),
    (
        V::Maximize,
        &["agrandir", "agrandis", "agrandir la fenetre"],
    ),
    (V::Minimize, &["reduire", "reduis", "reduire la fenetre"]),
    (V::SnapLeft, &["fenetre a gauche", "fenetre gauche"]),
    (V::SnapRight, &["fenetre a droite", "fenetre droite"]),
    (V::ShowDesktop, &["bureau", "afficher le bureau"]),
    (V::StartMenu, &["menu demarrer", "demarrer"]),
    (
        V::FileExplorer,
        &["explorateur", "explorateur de fichiers", "mes fichiers"],
    ),
    (V::Settings, &["parametres", "reglages"]),
    (
        V::TaskManager,
        &["gestionnaire des taches", "gestionnaire de taches"],
    ),
    (
        V::Lock,
        &["verrouiller", "verrouille", "verrouiller l'ecran"],
    ),
    (
        V::Screenshot,
        &["capture d'ecran", "capture ecran", "capture", "screenshot"],
    ),
    // --- Son et musique ---
    (
        V::VolumeUp,
        &[
            "monte le son",
            "plus fort",
            "volume plus",
            "monte le volume",
        ],
    ),
    (
        V::VolumeDown,
        &[
            "baisse le son",
            "moins fort",
            "volume moins",
            "baisse le volume",
        ],
    ),
    (V::Mute, &["muet", "coupe le son", "couper le son"]),
    (V::PlayPause, &["lecture", "pause", "play"]),
    (
        V::NextTrack,
        &["morceau suivant", "chanson suivante", "musique suivante"],
    ),
    (
        V::PreviousTrack,
        &[
            "morceau precedent",
            "chanson precedente",
            "musique precedente",
        ],
    ),
    // --- Présentation ---
    (
        V::StartSlideshow,
        &[
            "lance le diaporama",
            "lancer le diaporama",
            "lance la presentation",
            "lancer la presentation",
            "diaporama",
        ],
    ),
    (
        V::NextSlide,
        &["diapo suivante", "diapositive suivante", "slide suivante"],
    ),
    (
        V::PreviousSlide,
        &[
            "diapo precedente",
            "diapositive precedente",
            "slide precedente",
        ],
    ),
    (
        V::EndSlideshow,
        &[
            "quitte le diaporama",
            "quitter le diaporama",
            "fin du diaporama",
            "arrete le diaporama",
        ],
    ),
    (V::BlackScreen, &["ecran noir"]),
    // --- Écoute ---
    (
        V::PauseListening,
        &[
            "arrete d'ecouter",
            "arrete l'ecoute",
            "stop ecoute",
            "mode veille",
        ],
    ),
    (
        V::ResumeListening,
        &[
            "reprends l'ecoute",
            "reprend l'ecoute",
            "reveille toi",
            "ecoute moi",
        ],
    ),
];

/// Commandes suivies d'un argument : un mot-clé au début, puis ce qu'on veut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Keyword {
    /// « écris bonjour à tous »
    Write,
    /// « ouvre Spotify »
    OpenApp,
    /// « va sur YouTube »
    GoTo,
    /// « cherche recette de crêpes [sur YouTube] »
    Search,
}

const KEYWORDS: &[(Keyword, &[&str])] = &[
    (
        Keyword::Write,
        &["ecris", "ecrit", "ecrire", "tape", "taper"],
    ),
    (
        Keyword::OpenApp,
        &["ouvre", "ouvrir", "lance", "lancer", "demarre"],
    ),
    (
        Keyword::GoTo,
        &["va sur", "vas sur", "aller sur", "allez sur"],
    ),
    (
        Keyword::Search,
        &["cherche", "recherche", "chercher", "rechercher", "google"],
    ),
];

/// Moteurs reconnus en fin de recherche (« … sur YouTube »), dans l'ordre de test.
const ENGINES: &[(&str, SearchEngine)] = &[
    ("youtube", SearchEngine::Youtube),
    ("wikipedia", SearchEngine::Wikipedia),
    ("amazon", SearchEngine::Amazon),
    ("google maps", SearchEngine::Maps),
    ("maps", SearchEngine::Maps),
    ("images", SearchEngine::Images),
    ("google", SearchEngine::Google),
];

/// Mots d'hésitation enlevés au début (pas « allez » : « allez sur YouTube » est une commande).
const HESITATIONS: &[&str] = &[
    "euh", "heu", "hum", "bon", "ben", "bah", "ok", "okay", "alors", "donc", "et", "voila", "bref",
    "hein", "oui", "ouais", "nexora",
];

/// Fins de phrase de politesse enlevées des arguments (« ouvre Spotify s'il te plaît »).
const POLITENESS: &[&str] = &[
    "s'il te plait",
    "s'il te plaît",
    "sil te plait",
    "sil te plaît",
    "s'il vous plait",
    "s'il vous plaît",
    "sil vous plait",
    "sil vous plaît",
    "stp",
    "svp",
    "merci",
];

/// Résultat intermédiaire : commande simple ou mot-clé + argument (texte original).
#[derive(Debug)]
enum Match {
    Simple(VoiceIntent),
    Argument(Keyword, String),
}

/// Convertit une transcription française en intention, avec le catalogue d'applis intégré
/// (`KnownNames::builtin()`) pour les noms dits seuls (« Spotify »).
pub fn parse_intent(transcript: &str) -> Option<VoiceIntent> {
    static BUILTIN: OnceLock<KnownNames> = OnceLock::new();
    parse_intent_with(transcript, BUILTIN.get_or_init(KnownNames::builtin))
}

/// Comme [`parse_intent`], avec un catalogue d'applis fourni (ex. applis installées).
pub fn parse_intent_with(transcript: &str, apps: &dyn AppCatalog) -> Option<VoiceIntent> {
    let text = strip_hesitations(transcript);
    let mut found = analyse(&text, apps);
    if found.is_none() {
        // Phrase trop longue ou mélangée à une conversation : on essaie le début seul.
        // Uniquement le DÉBUT : une commande au milieu d'une phrase est presque
        // toujours quelqu'un qui parle, pas un ordre.
        let start = first_clause(&text);
        if !start.is_empty() && start != text.trim_matches([' ', '.', '!', '?']) {
            found = analyse(start, apps);
        }
    }
    match found? {
        Match::Simple(intent) => Some(intent),
        Match::Argument(keyword, argument) => {
            argument_intent(keyword, &clean_argument(keyword, &argument))
        }
    }
}

fn analyse(text: &str, apps: &dyn AppCatalog) -> Option<Match> {
    if let Some(found) = keyword_command(text) {
        return Some(found);
    }
    let normalized = normalize(text);
    let word_count = normalized.split(' ').count();
    if normalized.is_empty() || word_count > MAX_WORDS {
        return None;
    }

    // 1) Phrase exacte contenue dans le texte ; la plus longue gagne
    //    (« coupe le son » doit gagner sur « coupe »).
    let mut best: Option<(usize, &VoiceIntent)> = None;
    for (intent, phrases) in PHRASES {
        for phrase in *phrases {
            if contains_phrase(&normalized, phrase) && best.is_none_or(|(l, _)| phrase.len() > l) {
                best = Some((phrase.len(), intent));
            }
        }
    }
    if let Some((_, intent)) = best {
        return Some(Match::Simple(intent.clone()));
    }

    // 2) Juste le nom d'une appli ou d'un site : « Spotify », « la calculatrice ».
    if word_count <= MAX_NAME_WORDS && apps.contains(text) {
        return Some(Match::Argument(Keyword::OpenApp, text.to_string()));
    }

    // 3) Correspondance approchée sur tout le texte (faute de reconnaissance légère).
    let mut best: Option<(f64, &VoiceIntent)> = None;
    for (intent, phrases) in PHRASES {
        for phrase in phrases.iter().filter(|p| p.len() >= MIN_FUZZY_LEN) {
            let score = similarity(&normalized, phrase);
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, intent));
            }
        }
    }
    match best {
        Some((score, intent)) if score >= MIN_SIMILARITY => Some(Match::Simple(intent.clone())),
        _ => None,
    }
}

/// Si la phrase commence par un mot-clé (ouvre, cherche…), renvoie la commande.
fn keyword_command(original: &str) -> Option<Match> {
    let normalized = normalize(original);
    let words: Vec<&str> = normalized.split_whitespace().collect();
    if words.len() > MAX_ARGUMENT_WORDS {
        return None;
    }
    for (keyword, spellings) in KEYWORDS {
        for spelling in *spellings {
            let kw: Vec<&str> = spelling.split(' ').collect();
            let n = kw.len();
            if words.len() <= n || words[..n] != kw[..] {
                continue;
            }
            // « ouvre l'explorateur », « lance le diaporama », « ouvre un nouvel onglet » :
            // ce sont déjà des commandes simples (sauf pour la dictée : « écris copier »
            // doit écrire le mot « copier »).
            if *keyword != Keyword::Write {
                let rest = words[n..].join(" ");
                let without = without_fillers(&rest);
                for candidate in [normalized.clone(), rest, without] {
                    if let Some(intent) = phrase_intent(&candidate) {
                        return Some(Match::Simple(intent.clone()));
                    }
                }
            }
            // L'argument est pris dans le texte ORIGINAL (accents, majuscules).
            let argument = original.split_whitespace().skip(n).collect::<Vec<_>>();
            return Some(Match::Argument(*keyword, argument.join(" ")));
        }
    }
    None
}

/// Intention dont une phrase est exactement `phrase`.
fn phrase_intent(phrase: &str) -> Option<&'static VoiceIntent> {
    PHRASES
        .iter()
        .find(|(_, phrases)| phrases.contains(&phrase))
        .map(|(intent, _)| intent)
}

/// `phrase` apparaît dans `text` comme mots entiers (« l'explorateur » contient « explorateur »).
fn contains_phrase(text: &str, phrase: &str) -> bool {
    // `text` est normalisé, donc ASCII : les indices d'octets sont des limites de caractères.
    text.match_indices(phrase).any(|(start, _)| {
        let end = start + phrase.len();
        let before_ok = start == 0 || matches!(text.as_bytes()[start - 1], b' ' | b'\'');
        let after_ok = end == text.len() || text.as_bytes()[end] == b' ';
        before_ok && after_ok
    })
}

/// « Euh, bon, ouvre Spotify. » -> « ouvre Spotify. » (texte original, accents gardés).
fn strip_hesitations(original: &str) -> String {
    let words: Vec<&str> = original.split_whitespace().collect();
    let skipped = words
        .iter()
        .take_while(|w| {
            normalize(w)
                .replace('\'', " ")
                .split_whitespace()
                .all(|part| HESITATIONS.contains(&part))
        })
        .count();
    words[skipped..].join(" ")
}

/// « Enregistre, fais d'accord. » -> « Enregistre » : le morceau avant la première ponctuation.
fn first_clause(s: &str) -> &str {
    s.split([',', ';', ':', '.', '!', '?', '…'])
        .next()
        .unwrap_or("")
        .trim()
}

/// Enlève « s'il te plaît », « merci »… en fin d'argument.
fn strip_politeness(argument: &str) -> &str {
    let trimmed = argument.trim_end_matches(|c: char| c.is_whitespace() || ".!?".contains(c));
    for formula in POLITENESS {
        let Some(head) = strip_suffix_ignore_case(trimmed, formula) else {
            continue;
        };
        if head.is_empty() || head.ends_with([' ', ',']) {
            return head.trim_end_matches([' ', ',']);
        }
    }
    argument
}

fn strip_suffix_ignore_case<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    let suffix = suffix.replace('\'', "’");
    [suffix.replace('’', "'"), suffix]
        .into_iter()
        .find_map(|suffix| {
            let cut = s.len().checked_sub(suffix.len())?;
            (s.is_char_boundary(cut) && s[cut..].to_lowercase() == suffix).then(|| &s[..cut])
        })
}

/// Enlève ce que les voisins (ou toi) ont dit après le nom :
/// « YouTube, tu vas voir. » -> « YouTube » ; « Spotify s'il te plaît » -> « Spotify ».
fn clean_argument(keyword: Keyword, argument: &str) -> String {
    if keyword == Keyword::Write {
        return argument.to_string(); // la dictée garde tout
    }
    let argument = strip_politeness(argument);
    let cleaned = match keyword {
        Keyword::OpenApp | Keyword::GoTo => first_clause(argument),
        // Recherche : la première phrase.
        _ => argument
            .split(['.', '!', '?', '…'])
            .next()
            .unwrap_or("")
            .trim(),
    };
    let cleaned = if cleaned.is_empty() {
        argument
    } else {
        cleaned
    };
    cleaned.to_string()
}

fn argument_intent(keyword: Keyword, argument: &str) -> Option<VoiceIntent> {
    if keyword == Keyword::Write {
        let text = argument.trim_matches([' ', ',']);
        return (!text.is_empty()).then(|| V::Type(text.to_string()));
    }
    if without_fillers(argument).is_empty() {
        return None;
    }
    Some(match keyword {
        Keyword::OpenApp => V::OpenApp(argument.to_string()),
        Keyword::GoTo => V::OpenSite(argument.to_string()),
        _ => {
            let (query, engine) = split_engine(argument);
            if query.is_empty() {
                return None;
            }
            V::Search { query, engine }
        }
    })
}

/// « chats mignons sur YouTube » -> (« chats mignons », YouTube) ; sinon Google.
fn split_engine(query: &str) -> (String, SearchEngine) {
    const PUNCTUATION: [char; 7] = [' ', ',', '.', ';', ':', '!', '?'];
    let query = query.trim_matches(PUNCTUATION);
    let words: Vec<&str> = query.split_whitespace().collect();
    for (name, engine) in ENGINES {
        let suffix: Vec<&str> = std::iter::once("sur").chain(name.split(' ')).collect();
        let Some(cut) = words.len().checked_sub(suffix.len()).filter(|&c| c > 0) else {
            continue;
        };
        if words[cut..].iter().map(|w| normalize(w)).eq(suffix) {
            let rest = words[..cut].join(" ");
            return (rest.trim_matches(PUNCTUATION).to_string(), *engine);
        }
    }
    (query.to_string(), SearchEngine::Google)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn check(cases: &[(&str, Option<VoiceIntent>)]) {
        let failures: Vec<String> = cases
            .iter()
            .filter_map(|(text, expected)| {
                let got = parse_intent(text);
                (got != *expected).then(|| format!("{text:?} -> {got:?} (attendu {expected:?})"))
            })
            .collect();
        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }

    /// `CAS` de `test_commandes.py` : commandes simples (43 cas).
    #[test]
    fn prototype_simple_commands() {
        let cases = [
            ("Copier.", Some(V::Copy)),
            (" copié ! ", Some(V::Copy)),
            ("Colle", Some(V::Paste)),
            ("Annule.", Some(V::Undo)),
            ("Tout sélectionner", Some(V::SelectAll)),
            ("Monte le son", Some(V::VolumeUp)), // gagne sur « monte »
            ("Coupe le son.", Some(V::Mute)),    // gagne sur « coupe »
            ("Ferme l'onglet", Some(V::CloseTab)),
            ("Capture d'écran", Some(V::Screenshot)),
            ("Arrête l'écoute.", Some(V::PauseListening)),
            ("Copie", Some(V::Copy)),
            ("Coppier", Some(V::Copy)), // faute de reconnaissance -> approché
            ("Je vais copier ce texte dans le document", None), // conversation
            ("Bonjour", None),
            ("", None),
            ("Espace.", Some(V::Space)),
            ("Efface !", Some(V::Backspace)),
            ("Supprime.", Some(V::Delete)),
            ("Mets en gras.", Some(V::Bold)),
            ("Imprime.", Some(V::Print)),
            ("Ouvre l'explorateur", Some(V::FileExplorer)), // gagne sur « ouvre »
            ("Ouvre les paramètres", Some(V::Settings)),
            ("Rouvre l'onglet", Some(V::ReopenTab)),
            ("Retour.", Some(V::Back)),
            ("Page suivante", Some(V::Forward)),
            ("Actualise", Some(V::Refresh)),
            ("Zoom arrière", Some(V::ZoomOut)),
            ("Plein écran", Some(V::Fullscreen)),
            ("Fenêtre à gauche", Some(V::SnapLeft)), // gagne sur « gauche »
            ("Flèche du bas", Some(V::ArrowDown)),
            ("Gestionnaire des tâches", Some(V::TaskManager)),
            ("Presse-papiers", Some(V::ClipboardHistory)),
            ("Musique suivante", Some(V::NextTrack)),
            ("Baisse le son", Some(V::VolumeDown)), // ne déclenche pas « bas »
            ("Fini.", None),                        // mot court : pas d'approché avec « fin »
            ("Verrouiller.", Some(V::Lock)),
            ("Diapo suivante", Some(V::NextSlide)),
            ("Lance le diaporama.", Some(V::StartSlideshow)), // mot-clé mais commande connue
            ("Fin du diaporama", Some(V::EndSlideshow)),
            ("Recherche", Some(V::Find)), // seul = Ctrl+F
            ("Ouvre", Some(V::OpenFile)), // seul = Ctrl+O
            ("Ouvre les paramètres.", Some(V::Settings)),
            ("Ouvre un nouvel onglet", Some(V::NewTab)),
        ];
        assert_eq!(cases.len(), 43);
        check(&cases);
    }

    /// `CAS_ARGUMENT` de `test_commandes.py` : commandes à argument et phrases réelles (34 cas).
    #[test]
    fn prototype_argument_commands() {
        let search = |query: &str| {
            Some(V::Search {
                query: s(query),
                engine: SearchEngine::Google,
            })
        };
        let cases = [
            ("Ouvre Spotify.", Some(V::OpenApp(s("Spotify")))),
            (
                "Lance la calculatrice",
                Some(V::OpenApp(s("la calculatrice"))),
            ),
            ("Va sur YouTube.", Some(V::OpenSite(s("YouTube")))),
            ("Cherche recette de crêpes.", search("recette de crêpes")),
            (
                "Cherche comment copier un fichier",
                search("comment copier un fichier"), // pas Ctrl+C !
            ),
            ("Écris, Bonjour à tous.", Some(V::Type(s("Bonjour à tous.")))),
            ("Écris copier", Some(V::Type(s("copier")))), // écrit le mot
            (
                "Tape je serai en retard de dix minutes, désolé.",
                Some(V::Type(s("je serai en retard de dix minutes, désolé."))),
            ),
            // Juste le nom d'une appli ou d'un site : on l'ouvre.
            ("YouTube.", Some(V::OpenApp(s("YouTube")))),
            ("Calculatrice.", Some(V::OpenApp(s("Calculatrice")))),
            ("La calculatrice", Some(V::OpenApp(s("La calculatrice")))),
            ("Spotify", Some(V::OpenApp(s("Spotify")))),
            ("Bloc-notes", Some(V::OpenApp(s("Bloc-notes")))),
            ("What's App ?", Some(V::OpenApp(s("What's App")))),
            ("Painte.", Some(V::OpenApp(s("Painte")))), // faute sur « Paint »
            ("Terminale.", Some(V::OpenApp(s("Terminale")))), // faute sur « Terminal »
            ("Chromes", Some(V::OpenApp(s("Chromes")))),
            (
                "Ouvre la calculatrisse",
                Some(V::OpenApp(s("la calculatrisse"))),
            ),
            ("Mineur", None), // n'ouvre pas le Minuteur
            ("World", None),  // n'ouvre pas Word
            // Phrases relevées en salle de cours : commande + hésitation ou conversation.
            ("Va sur YouTube, tu vas voir.", Some(V::OpenSite(s("YouTube")))),
            (
                "Euh, ouvre Spotify s'il te plaît.",
                Some(V::OpenApp(s("Spotify"))),
            ),
            ("Enregistre, fais d'accord.", Some(V::Save)),
            ("Bon, ok, copier.", Some(V::Copy)),
            ("Allez sur YouTube", Some(V::OpenSite(s("YouTube")))),
            // Conversations réelles : rien ne doit se déclencher.
            (
                "mais qu'il est capable de s'ilver, imprimer, qu'il est capable de s'ilver, imprimer, c'est ça ?",
                None,
            ),
            ("je fais ajouter ou Spotify,", None),
            (
                "La notion que c'est une simulation, apparemment, restart, abonne.",
                None,
            ),
            ("Merci d'avoir regardé l'onglet.", None),
            ("C'est bon, c'est bon.", None),
            ("Non, non, non.", None),
            ("Au revoir.", None),
            ("Allons-y !", None),
            (
                "Il ne faut pas me réveiller, il ne faut pas me réveiller,",
                None,
            ),
        ];
        assert_eq!(cases.len(), 34);
        check(&cases);
    }

    #[test]
    fn extra_commands() {
        check(&[
            ("Nexora, sélectionne tout", Some(V::SelectAll)),
            ("Nexora copie", Some(V::Copy)),
            ("clic droit", Some(V::RightClick)),
            ("ouvre le navigateur", Some(V::OpenBrowser)),
            ("défile vers le bas", Some(V::ScrollDown)),
            ("Réveille-toi !", Some(V::ResumeListening)),
            (
                "tape bonjour tout le monde",
                Some(V::Type(s("bonjour tout le monde"))),
            ),
            ("il fait beau", None),
            ("Écris", None),
            (
                "Cherche chats mignons sur YouTube.",
                Some(V::Search {
                    query: s("chats mignons"),
                    engine: SearchEngine::Youtube,
                }),
            ),
            (
                "Recherche Marie Curie sur Wikipédia s'il vous plaît",
                Some(V::Search {
                    query: s("Marie Curie"),
                    engine: SearchEngine::Wikipedia,
                }),
            ),
            (
                "cherche pizzeria sur google maps",
                Some(V::Search {
                    query: s("pizzeria"),
                    engine: SearchEngine::Maps,
                }),
            ),
            (
                "Va sur le site de la SNCF merci",
                Some(V::OpenSite(s("le site de la SNCF"))),
            ),
        ]);
    }

    #[test]
    fn app_names_depend_on_the_catalog() {
        let none = KnownNames::default();
        assert_eq!(parse_intent_with("Spotify", &none), None);
        // Les commandes à mot-clé ne dépendent pas du catalogue.
        assert_eq!(
            parse_intent_with("Ouvre Spotify", &none),
            Some(V::OpenApp(s("Spotify")))
        );
        let installed = KnownNames::new(["Visual Studio Code"]);
        assert_eq!(
            parse_intent_with("Visual Studio Code.", &installed),
            Some(V::OpenApp(s("Visual Studio Code")))
        );
    }

    #[test]
    fn phrase_table_is_consistent() {
        let mut seen = std::collections::HashSet::new();
        for (intent, phrases) in PHRASES {
            for phrase in *phrases {
                assert_eq!(
                    normalize(phrase),
                    *phrase,
                    "« {phrase} » n'est pas normalisée"
                );
                assert!(
                    phrase.split(' ').count() <= MAX_WORDS,
                    "« {phrase} » est trop longue"
                );
                assert!(seen.insert(*phrase), "« {phrase} » en double ({intent:?})");
            }
        }
        for intent in VoiceIntent::SIMPLE {
            assert!(
                PHRASES.iter().any(|(i, _)| i == intent),
                "{intent:?} n'a pas de phrase"
            );
        }
    }
}
