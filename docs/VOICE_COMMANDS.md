# Commandes vocales (français)

Parser : `nexora_voice::parse_intent` (porté du prototype `prototypes/voice-python/commandes.py`).
Intentions : `nexora_core::VoiceIntent` ; actions par défaut : `Config::default()` (modifiables dans la config TOML).

## Comment une phrase est reconnue

1. **Nettoyage** : minuscules, sans accents ni ponctuation (« Copié ! » -> « copie »).
2. **Hésitations ignorées au début** : « euh », « bon », « ok », « alors »… et le préfixe « Nexora » (« Euh, bon, copie » -> « copie »).
3. **Commandes à argument** si la phrase commence par un mot-clé (jusqu'à 25 mots) :

   | Mot-clé | Intention | Exemple |
   |---|---|---|
   | écris, écrit, écrire, tape, taper | `type` (dictée, texte tel quel) | « Écris bonjour à tous. » |
   | ouvre, ouvrir, lance, lancer, démarre | `open_app` | « Ouvre Spotify s'il te plaît » -> `Spotify` |
   | va sur, vas sur, aller sur, allez sur | `open_site` | « Va sur YouTube, tu vas voir. » -> `YouTube` |
   | cherche, recherche, chercher, rechercher, google | `search` | « Cherche chats mignons sur YouTube » |

   Si la suite du mot-clé est déjà une commande simple, elle gagne : « ouvre l'explorateur », « lance le diaporama », « ouvre un nouvel onglet ». Sauf pour la dictée : « écris copier » tape le mot « copier ».
   L'argument est pris dans le texte original (accents, majuscules). On enlève la politesse finale (« s'il te plaît », « stp », « merci ») et, pour une appli ou un site, ce qui suit la première ponctuation.
   Recherche : « … sur YouTube / Wikipédia / Amazon / Google Maps / Maps / images / Google » choisit le moteur (Google par défaut).
4. **Commandes simples** : **4 mots maximum** (au-delà, c'est une conversation, pas un ordre).
   - phrase exacte contenue dans le texte, en mots entiers ; **la plus longue gagne** (« coupe le son » -> muet, pas « coupe ») ;
   - sinon, **nom d'appli ou de site dit seul** (3 mots max) : « Spotify », « la calculatrice » -> `open_app` (catalogue `AppCatalog`, voir plus bas) ;
   - sinon, **correspondance approchée** (ressemblance ≥ 0,8) pour les phrases d'au moins 5 lettres : « Coppier » -> copier, mais « Fini » ne déclenche pas « fin ».
5. Si rien ne correspond, on réessaie avec **le début de la phrase seul** (avant la première ponctuation) : « Enregistre, fais d'accord. » -> enregistrer. Jamais une commande au milieu d'une phrase.

## Commandes simples

| Phrases | Intention | Action par défaut |
|---|---|---|
| **Édition** | | |
| copier, copie | `copy` | Ctrl+C |
| coller, colle | `paste` | Ctrl+V |
| couper, coupe | `cut` | Ctrl+X |
| annuler, annule | `undo` | Ctrl+Z |
| rétablir, rétablis, refaire | `redo` | Ctrl+Y |
| tout sélectionner, sélectionne tout | `select_all` | Ctrl+A |
| enregistrer, enregistre, sauvegarder, sauvegarde | `save` | Ctrl+S |
| rechercher, recherche, chercher (seuls) | `find` | Ctrl+F |
| nouveau, nouveau fichier, nouveau document | `new_file` | Ctrl+N |
| ouvrir, ouvre (seuls), ouvrir un fichier | `open_file` | Ctrl+O |
| imprimer, imprime | `print` | Ctrl+P |
| gras, en gras, mettre en gras | `bold` | Ctrl+B |
| italique, en italique | `italic` | Ctrl+I |
| souligner, souligne | `underline` | Ctrl+U |
| presse-papiers, historique du presse-papier | `clipboard_history` | Win+V |
| **Touches** | | |
| entrée, valider, valide | `enter` | Entrée |
| échap, échappe, escape | `escape` | Échap |
| espace | `space` | Espace |
| tabulation, tab | `tab` | Tab |
| supprimer, supprime | `delete` | Suppr |
| effacer, efface, retour arrière | `backspace` | Retour arrière |
| haut / bas / gauche / droite, flèche du haut… | `arrow_up` / `arrow_down` / `arrow_left` / `arrow_right` | flèches |
| début, début de ligne / fin, fin de ligne | `home` / `end` | Début / Fin |
| monter, monte, remonter, défile vers le haut | `scroll_up` | scroll |
| descendre, descends, défile vers le bas | `scroll_down` | scroll |
| clic droit | `right_click` | clic droit |
| **Navigateur** | | |
| navigateur, ouvre le navigateur | `open_browser` | ouvre le navigateur |
| nouvel onglet, nouvelle page | `new_tab` | Ctrl+T |
| fermer l'onglet, ferme l'onglet | `close_tab` | Ctrl+W |
| rouvrir l'onglet, rouvre l'onglet | `reopen_tab` | Ctrl+Maj+T |
| onglet suivant / précédent | `next_tab` / `previous_tab` | Ctrl+Tab / Ctrl+Maj+Tab |
| page précédente, précédent, retour | `back` | Alt+← |
| page suivante | `forward` | Alt+→ |
| actualiser, actualise, rafraîchir, recharger | `refresh` | F5 |
| zoomer, zoom, zoom avant | `zoom_in` | Ctrl+(+ pavé num.) |
| dézoomer, dézoom, zoom arrière | `zoom_out` | Ctrl+(- pavé num.) |
| plein écran | `fullscreen` | F11 |
| **Fenêtres et système** | | |
| fermer la fenêtre, ferme la fenêtre | `close_window` | Alt+F4 |
| changer de fenêtre, fenêtre suivante | `switch_window` | Alt+Tab |
| agrandir / réduire (la fenêtre) | `maximize` / `minimize` | Win+↑ / Win+↓ |
| fenêtre à gauche / à droite | `snap_left` / `snap_right` | Win+← / Win+→ |
| bureau, afficher le bureau | `show_desktop` | Win+D |
| menu démarrer, démarrer | `start_menu` | Win |
| explorateur, explorateur de fichiers, mes fichiers | `file_explorer` | Win+E |
| paramètres, réglages | `settings` | Win+I |
| gestionnaire des tâches | `task_manager` | Ctrl+Maj+Échap |
| verrouiller, verrouille, verrouiller l'écran | `lock` | `LockWorkStation` (Windows) / `loginctl lock-session` (Linux) |
| capture d'écran, capture | `screenshot` | Impr. écran |
| **Son et musique** | | |
| monte le son, plus fort, volume plus | `volume_up` | touche volume + |
| baisse le son, moins fort, volume moins | `volume_down` | touche volume − |
| muet, coupe le son | `mute` | touche muet |
| lecture, pause, play | `play_pause` | lecture/pause |
| morceau / chanson / musique suivant(e) | `next_track` | piste suivante |
| morceau / chanson / musique précédent(e) | `previous_track` | piste précédente |
| **Présentation** | | |
| lance le diaporama, lance la présentation, diaporama | `start_slideshow` | F5 |
| diapo suivante / précédente | `next_slide` / `previous_slide` | → / ← |
| quitte le diaporama, fin du diaporama | `end_slideshow` | Échap |
| écran noir | `black_screen` | B (PowerPoint) |
| **Écoute** | | |
| arrête l'écoute, arrête d'écouter, mode veille | `pause_listening` | met Nexora en pause |
| reprends l'écoute, réveille-toi, écoute-moi | `resume_listening` | reprend |

La liste complète des variantes est dans `crates/nexora-voice/src/parser.rs` (`PHRASES`).

## Commandes à argument

| Intention | Action |
|---|---|
| `type(texte)` | tape le texte |
| `open_app(nom)` | `Action::OpenApp` : le backend résout le nom (appli installée, sinon site) |
| `open_site(nom)` | `Action::OpenUrl` : « google point com » -> `https://google.com`, sinon premier résultat DuckDuckGo |
| `search { query, engine }` | `Action::OpenUrl` vers le moteur choisi |

## Noms d'applis dits seuls

`parse_intent` utilise `KnownNames::builtin()` (alias et sites courants du prototype : calculatrice, bloc-notes, YouTube, Spotify…). Petites fautes tolérées (ressemblance ≥ 0,9 : « Painte » -> Paint) mais pas plus (« Mineur » n'ouvre pas le Minuteur). Pour les applis réellement installées, fournir un autre `AppCatalog` via `parse_intent_with` (index du menu Démarrer / fichiers `.desktop` : à venir).

À prévoir : mode push-to-talk vs écoute continue, indice de vocabulaire pour Whisper (`initial_prompt`).
