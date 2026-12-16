# POC viewer de détection natif — Nexora

## Objectif
Créer une application desktop Tauri 2 + React/TypeScript affichant le flux webcam avec **ROI rotatée de suivi**, 21 landmarks et squelette, geste reconnu et actions journalisées. Utiliser exclusivement le pipeline Rust existant (`Camera`, `OnnxHandTracker`, `Engine<LogBackend>`), **sans sidecar Python ni actions système réelles**. Priorité de validation : Linux Asahi, webcam `/dev/video1` ; garder la compilation Windows visée par le projet.

## État constaté
- `app/` n’existe pas ; workspace Cargo dans `Cargo.toml`, CI Linux/Windows dans `.github/workflows/ci.yml`.
- `crates/nexora-vision/src/hand/onnx.rs` fournit `detect(&RgbFrame) -> Option<HandResult>` avec landmarks, latéralité, score et `roi` ; `crates/nexora-vision/src/camera.rs` fournit la capture. `CameraHandTracker::next()` perd les données utiles au viewer : ne pas s’en servir pour le flux détaillé.
- `Engine::current_gesture()` existe déjà ; `LogBackend` conserve les actions sans toucher au système.
- La ROI correspond au crop d’inférence/suivi et **n’est pas** la boîte du détecteur de paume ; les sept points de paume ne sont pas disponibles à chaque frame. Ne pas les inventer ou les afficher comme tels.
- `.agents/plans/DETECTION-VIEWER-POC.md` décrit un ancien plan Python devenu obsolète pour cet objectif ; ne pas le mettre en œuvre.

## Changements prévus
1. **Scaffold desktop** : créer `app/` avec Tauri 2 + Vite React/TypeScript (bun), interface mono-page. Relier `app/src-tauri` au workspace Cargo et aux crates `nexora-vision`, `nexora-engine`, `nexora-core`, `nexora-input`. Documenter les dépendances système Linux Tauri, notamment WebKitGTK, et adapter la CI pour permettre la compilation/clippy/test du workspace sur Ubuntu et Windows ; ajouter vérification TypeScript/build via bun. Ne pas modifier la logique de classification existante.
2. **Capture et transport côté Tauri** (`app/src-tauri/src/vision.rs`, enregistrement dans `main.rs`/`lib.rs`) : commandes démarrer/arrêter et état/erreurs explicites ; index caméra configurable (défaut pratique 1 sur Asahi, possibilité de sélection automatique), modèles via `default_models_dir()` et `NEXORA_MODELS_DIR`. Dans un worker non bloquant pour l’UI : `Camera::frame()` → `OnnxHandTracker::detect()` → `Engine<LogBackend>::on_frame()` → encodage JPEG → émission d’un événement `vision://frame` avec image base64, dimensions, ROI **en pixels**, landmarks normalisés, score/latéralité, geste stabilisé, actions de la frame et FPS. Réutiliser la logique d’encodage de `hand_probe` seulement si cela reste pertinent ; placer les dépendances JPEG/base64 côté app plutôt que dans les crates de vision. Prévoir arrêt idempotent, interdiction de deux captures concurrentes, nettoyage du worker à la fermeture, signalement des erreurs caméra/modèle/inférence et absence de main (`hand: null`, geste réinitialisé par le moteur). Gérer le débit/les frames en attente pour ne pas saturer le frontend ; plafonner l’émission à ~15 fps si nécessaire sans fausser la classification.
3. **Viewer React** (`app/src/components/DetectionViewer.tsx`, `app/src/App.tsx`) : canvas avec dessin de l’image, ROI rotatée calculée depuis ses quatre coins, 21 points et les 21 connexions du squelette ; étiquettes visibles « ROI de suivi », geste, latéralité, FPS et dernières actions journalisées. Cases à cocher ROI/points/squelette, option miroir transformant image et overlays ensemble mais pas les textes. Décoder l’image de façon asynchrone sans afficher des frames anciennes hors ordre ; adapter le rendu à la taille du canvas tout en conservant le ratio de l’image. Boutons démarrer/arrêter, champ index caméra, états chargement/arrêt/erreur, abonnement aux événements avec désabonnement lors du démontage.
4. **Docs** : actualiser `README.md` et `docs/ARCHITECTURE.md` (démarrage Tauri, téléchargement des modèles ONNX déjà prévu dans `ml/scripts/fetch_models.py`, choix de caméra Asahi, fonctionnement local/Rust, limites du POC). Clarifier dans `.agents/TODO.md` que l’ancien plan Python du viewer est remplacé par ce plan après livraison, sans effacer l’historique.

## Vérification (pendant l’exécution, pas en mode plan)
- Tests Rust sans matériel sur le payload ROI/landmarks et le cycle start/stop via une couche de capture/inférence simulable ; vérifier également l’absence de main et les erreurs. Tests front de géométrie ROI, miroir et overlays avec données synthétiques ; vérification de type et build (`bun run build`).
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` ; CI Ubuntu/Windows avec prérequis Tauri adaptés. Vérifier les features `camera,onnx` utilisées par l’app.
- Test manuel sur Asahi : modèles présents, `/dev/video1`, démarrer/arrêter plusieurs fois, aucun worker/caméra restant ; vérifier superposition des 21 points/ROI sur la main, mode miroir, geste et journal d’actions sans mouvement/clic système. Observer débit et réactivité de l’UI ; confirmer que les erreurs d’ouverture caméra ou modèles manquants sont compréhensibles.

## Limites / risques
- Débit JPEG/base64 via événements Tauri et charge CPU ONNX : limiter la fréquence d’envoi, profiler avant d’optimiser le transport. L’arrêt peut attendre une lecture caméra bloquante : éviter tout blocage du thread UI et documenter ce cas si nécessaire.
- Vérification matérielle Windows hors périmètre immédiat ; garder une compilation CI Windows. Aucun moteur vocal, aucun backend d’entrée réel, aucune détection de paume à chaque image ni sept points de paume dans ce POC.

## Décisions validées
- Priorité : viewer ; source : Rust ONNX natif ; overlay : ROI de suivi + landmarks (pas sept points de paume) ; validation matérielle : Linux Asahi `/dev/video1`.
