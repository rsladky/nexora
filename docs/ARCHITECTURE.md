# Architecture

```
Webcam ─► nexora-vision  ─ GestureEvent ─┐
                                         ├─► Mapper (nexora-core, config TOML) ─ Action ─► nexora-input
Micro  ─► nexora-voice   ─ VoiceIntent ──┘
                                                       ▲
                          Tauri commands/events ◄──► UI React
```

## Crates

- **nexora-core** : `Gesture`, `VoiceIntent`, `Action`, `Event`, `Config` (TOML), `Mapper`. Aucun I/O : 100 % testable.
- **nexora-vision** : trait `HandTracker` (caméra+ONNX ou mock), `classify()` à règles. Feature `camera` (désactivée par défaut) : capture webcam RGB (`v4l` sous Linux, `nokhwa` ailleurs), sonde `cargo run -p nexora-vision --features camera --example camera_probe`. Module `hand` : détecteur de paume + landmarks MediaPipe (ROI rotatée, suivi sans re-détection, filtre One-Euro) ; logique pure testée en CI, inférence `ort` derrière la feature `onnx` (modèles via `ml/scripts/fetch_models.py`, dossier `models/` ou `NEXORA_MODELS_DIR`). Sonde : `cargo run --release -p nexora-vision --features camera,onnx --example hand_probe -- 1 300 --serve` (flux MJPEG annoté sur `http://127.0.0.1:8080`). À venir : MLP ONNX.
- **nexora-voice** : trait `SpeechRecognizer`, `parse_intent()` FR. À venir : `cpal`, VAD, `whisper-rs`. Référence fonctionnelle : le prototype Python `prototypes/voice-python/` (Windows, hors CI), à porter ici.
- **nexora-engine** : `Engine<B: InputBackend>` relie `classify` + `GestureTracker` (debounce) + `parse_intent` + `Mapper` + backend. `on_frame()` / `on_transcript()`. Démo sans matériel : `cargo run -p nexora-engine --example simulate` ; démo caméra réelle : `cargo run --release -p nexora-engine --features live --example live`.
- **nexora-input** : trait `InputBackend`, `LogBackend`. À venir : backends `enigo` et `uinput` (features Cargo).

## Choix

- **Tout Rust à l'exécution** : un seul binaire, pas de runtime Python à packager. Python ne sert qu'à entraîner/exporter (`ml/`).
- **Traits + mocks** : chaque couche matérielle (caméra, micro, système) est derrière un trait pour tester sans matériel.
- **Wayland** : le contrôle souris/clavier passe par `uinput` (règle udev requise) ; X11 et Windows par `enigo`.
- **Vie privée** : tout est traité en local, aucune donnée caméra/audio ne quitte la machine.

## Viewer natif Tauri (POC livré)

`app/src-tauri/src/vision.rs` lance un worker distinct de l'UI : `Camera::frame()` → `OnnxHandTracker::detect()` → `Engine<LogBackend>::on_frame()` sur **chaque** frame. L'image non miroir est encodée en JPEG/base64 uniquement pour l'affichage ; le payload `vision://frame` inclut dimensions, ROI de suivi en **pixels** (`cx`, `cy`, `size`, `rotation` en radians), 21 landmarks normalisés (image source), score, latéralité, geste stabilisé, actions journalisées et FPS. `hand: null` signifie absence de main ; le moteur reçoit `None` et réinitialise le geste selon son debounce habituel. Le React canvas applique ensemble miroir et letterbox à l'image, à la ROI (quatre coins rotatés), aux points et au squelette ; les textes HTML ne sont jamais inversés.

Commandes `start_vision`, `stop_vision`, `vision_status`, `acknowledge_frame` ; événements `vision://frame`, `vision://status`. Une seule capture est permise ; l'arrêt est idempotent et ne bloque pas le thread UI, même si le pilote retarde `Camera::frame()`. Au plus une image attend un accusé de réception et l'émission est plafonnée à ~15 FPS, sans sauter d'inférence/classification. Les actions en attente sont bornées. La fermeture de l'app demande l'arrêt du worker. Les erreurs modèle/caméra/inférence sont remontées au frontend. Les modèles sont dans `models/` ou `NEXORA_MODELS_DIR`, téléchargeables avec `cd ml && uv run --group convert scripts/fetch_models.py` ; caméra par défaut index 1 pour Asahi, champ vide = auto. Code Rust natif, sans sidecar Python, ni véritable backend d'entrée système.

La ROI est **le crop de suivi/inférence** et non une boîte de paume détectée à chaque frame : les sept points-clés de paume ne sont pas présents et ne sont pas fabriqués. Le transport JPEG/base64 est une solution POC (coût CPU), à profiler avant optimisation. Les anciennes commandes `engine_start`/`engine_stop` et la reconnaissance vocale restent des développements futurs.

## Caméra sur Asahi Linux (Mac Apple Silicon)

La webcam est `/dev/video1` (driver `apple-isp`, NV12 uniquement) ; `/dev/video0` est le décodeur vidéo matériel `avd`, pas une caméra. `nokhwa` échoue sur ce pilote (intervalle de trames `256/7680` non réduit), d'où le backend `v4l` direct sous Linux. La sélection automatique ignore `avd`.
