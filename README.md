# Nexora — Gestes · Voix · IA

Application desktop (Windows + Linux) pour contrôler son ordinateur avec les gestes de la main (webcam) et la voix. Projet YDAYS 2026-2027 (semaine C), Ynov Campus.

**Objectif MVP** : ≥ 5 gestes et ≥ 10 commandes vocales fiables, mappings personnalisables, tests utilisateurs.

## Stack

| Couche | Techno |
|---|---|
| App desktop | Tauri v2 (Rust) + React/TypeScript (Vite, bun) |
| Gestes | caméra `v4l` (Linux) / `nokhwa` (Windows) → modèles mains ONNX via `ort` → classifieur |
| Voix | `cpal` → `whisper-rs` (FR) → parser d'intentions |
| Actions système | `enigo` (Windows/X11), `uinput` (Wayland) |
| Entraînement | Python (`uv`) dans `ml/`, export ONNX |

## Structure

```
crates/nexora-core     types, Mapper événements→actions, config TOML
crates/nexora-vision   landmarks + classifieur de gestes
crates/nexora-voice    reconnaissance vocale + parser FR
crates/nexora-input    exécution des actions (souris/clavier)
app/                   Tauri 2 + React : viewer de détection natif (POC)
ml/                    collecte de données + entraînement (Python)
prototypes/voice-python  prototype vocal Python autonome (Windows), référence pour nexora-voice
docs/                  architecture, catalogues, roadmap
```

## Démarrage

```sh
# Linux (Arch / Asahi) : prérequis Rust, bun, compilateur C, WebKitGTK 4.1,
# GTK3, libsoup3, pkg-config, CMake et libclang (pour v4l).
sudo pacman -S --needed base-devel cmake clang pkgconf gtk3 webkit2gtk-4.1 libsoup3
# Ubuntu : sudo apt-get install build-essential cmake clang libclang-dev pkg-config \
#   libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libudev-dev

cd ml && uv run --group convert scripts/fetch_models.py && cd ..  # modèles mains ONNX
# Ou NEXORA_MODELS_DIR=/chemin/vers/les/modeles (environnement du processus Tauri).
cargo test --workspace
cd app && bun install --frozen-lockfile && bun run tauri dev
```

Le POC démarre par défaut sur **l'index caméra 1** (`/dev/video1` sur Asahi) ; laisser le champ vide pour choisir automatiquement une caméra disponible, ou saisir un autre index sur Windows/Linux. ROI de suivi rotatée, 21 landmarks et squelette sont affichés sur l'image ; le mode miroir inverse l'image et les tracés ensemble. L'envoi au viewer est plafonné à 30 images/s ; le débit effectif dépend de la caméra, de l'inférence ONNX et du rendu. « FPS capture » mesure la boucle de traitement, pas les images réellement affichées. Les gestes stabilisés et actions sont calculés en Rust, mais **seul `LogBackend` journalise les actions** : aucun clic/mouvement système, aucun moteur vocal ou sidecar Python. Les sept points-clés du détecteur de paume ne sont pas accessibles à chaque frame et ne sont pas affichés. Si la caméra ne s'ouvre pas ou si les modèles manquent, le viewer indique l'erreur. L'arrêt est asynchrone et peut attendre une lecture caméra bloquée dans le pilote.

Contrôles : `cd app && bun run test && bun run build` ; `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`. Test webcam Asahi/Windows à effectuer sur matériel. Wayland : l'accès à `/dev/uinput` (`scripts/setup-linux.sh`) concerne seulement les futurs backends d'actions, **pas** ce viewer.

## Docs

- [Architecture](docs/ARCHITECTURE.md) · [Gestes](docs/GESTURES.md) · [Commandes vocales](docs/VOICE_COMMANDS.md)
- [Roadmap](docs/ROADMAP.md) · [Contribuer](docs/CONTRIBUTING.md)
