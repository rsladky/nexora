//! Outils de comparaison entre le texte transcrit et nos listes de phrases.

/// Mots ignorés en tête d'un nom (« l'application Spotify » -> « spotify »).
const FILLER_WORDS: &[&str] = &[
    "le",
    "la",
    "les",
    "l",
    "un",
    "une",
    "des",
    "du",
    "de",
    "d",
    "sur",
    "site",
    "application",
    "appli",
    "logiciel",
];

/// « ` Copié ! ` » -> « `copie` » : minuscules, sans accents ni ponctuation.
/// Les apostrophes sont gardées (« l'onglet ») et les espaces normalisés.
pub(crate) fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        let folded = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'ç' => 'c',
            'ñ' => 'n',
            'œ' => {
                out.push_str("oe");
                continue;
            }
            'æ' => {
                out.push_str("ae");
                continue;
            }
            '\'' | '’' | '‘' | 'ʼ' => '\'',
            c if c.is_ascii_lowercase() || c.is_ascii_digit() => c,
            _ => ' ',
        };
        out.push(folded);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// « `l'application Spotify.` » -> « `spotify` » (pour comparer avec nos listes).
pub(crate) fn without_fillers(s: &str) -> String {
    normalize(s)
        .replace('\'', " ")
        .split_whitespace()
        .skip_while(|w| FILLER_WORDS.contains(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// « `Bloc-notes` », « `What's App` » -> « `blocnotes` », « `whatsapp` » :
/// Whisper n'écrit pas toujours les noms de marque pareil, on compare sans espaces.
pub(crate) fn compact(s: &str) -> String {
    without_fillers(s).replace(' ', "")
}

/// Ressemblance entre 0 et 1 : `2 * M / (|a| + |b|)`, M = caractères en commun selon
/// Ratcliff/Obershelp. C'est le `difflib.SequenceMatcher.ratio()` du prototype Python,
/// avec lequel les seuils (0.8, 0.9) ont été réglés.
pub(crate) fn similarity(a: &str, b: &str) -> f64 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    2.0 * matching_chars(&a, &b) as f64 / (a.len() + b.len()) as f64
}

/// Plus long bloc commun, puis récursion à gauche et à droite de ce bloc.
fn matching_chars(a: &[char], b: &[char]) -> usize {
    // (fin dans a, fin dans b, longueur) du plus long bloc ; le premier trouvé gagne,
    // comme `find_longest_match` de difflib.
    let (mut end_a, mut end_b, mut len) = (0, 0, 0);
    let mut prev = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![0usize; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            if ca == cb {
                cur[j + 1] = prev[j] + 1;
                if cur[j + 1] > len {
                    (end_a, end_b, len) = (i + 1, j + 1, cur[j + 1]);
                }
            }
        }
        prev = cur;
    }
    if len == 0 {
        return 0;
    }
    let (start_a, start_b) = (end_a - len, end_b - len);
    len + matching_chars(&a[..start_a], &b[..start_b]) + matching_chars(&a[end_a..], &b[end_b..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_folds_accents_and_punctuation() {
        assert_eq!(normalize("  Copié ! "), "copie");
        assert_eq!(normalize("Ferme l’onglet."), "ferme l'onglet");
        assert_eq!(normalize("Presse-papiers"), "presse papiers");
        assert_eq!(normalize("Œuvre à Noël"), "oeuvre a noel");
    }

    #[test]
    fn fillers_and_compact() {
        assert_eq!(without_fillers("l'application Spotify."), "spotify");
        assert_eq!(compact("What's App ?"), "whatsapp");
        assert_eq!(compact("Bloc-notes"), "blocnotes");
        assert_eq!(compact("La calculatrice"), "calculatrice");
    }

    #[test]
    fn similarity_matches_difflib() {
        // Valeurs de `difflib.SequenceMatcher(None, a, b).ratio()`.
        assert!((similarity("coppier", "copier") - 12.0 / 13.0).abs() < 1e-9);
        assert!((similarity("painte", "paint") - 10.0 / 11.0).abs() < 1e-9);
        assert!((similarity("world", "word") - 8.0 / 9.0).abs() < 1e-9);
        assert!((similarity("abcd", "bcda") - 0.75).abs() < 1e-9);
        assert_eq!(similarity("", ""), 1.0);
        assert_eq!(similarity("abc", ""), 0.0);
    }
}
