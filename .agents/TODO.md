# TODO

## Livré

- [x] **Viewer de détection natif (POC)** : capture et inférence Rust ONNX dans Tauri, ROI de suivi rotatée, 21 landmarks/squelette, geste et actions journalisées par `LogBackend`. Plan validé : [`.agent/plans/NATIVE-DETECTION-VIEWER-POC.md`](../.agent/plans/NATIVE-DETECTION-VIEWER-POC.md).

## Historique / plus tard

- L'ancien [plan Python `plans/DETECTION-VIEWER-POC.md`](plans/DETECTION-VIEWER-POC.md) proposait un sidecar MediaPipe et un rectangle de paume avec sept points-clés. **Remplacé par le POC natif**, sans sidecar ni sept points de paume (indisponibles à chaque frame). Conserver ce plan comme référence historique, ne pas le développer pour ce viewer.
- [ ] Validation manuelle sur caméra Asahi `/dev/video1` et matériel Windows ; mesurer débit et charge CPU de l'émission JPEG/base64.
