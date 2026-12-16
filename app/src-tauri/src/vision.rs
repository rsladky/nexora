//! Capture native isolée du thread UI ; seule l'émission d'événements transporte les images.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use base64::Engine as _;
use nexora_core::{Action, Config, Gesture};
use nexora_engine::Engine;
use nexora_input::LogBackend;
use nexora_vision::camera::Camera;
use nexora_vision::hand::{default_models_dir, HandResult, OnnxHandTracker};
use nexora_vision::RgbFrame;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// Plafond d'émission du viewer : 30 images/s, sous réserve du débit de l'inférence.
const FRAME_EMIT_INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / 30);

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
}

#[derive(Clone, Debug, Serialize)]
pub struct Status {
    phase: Phase,
    error: Option<String>,
}

impl Status {
    fn new(phase: Phase, error: Option<String>) -> Self {
        Self { phase, error }
    }
}

#[derive(Clone, Debug, Serialize)]
struct RoiPayload {
    cx: f32,
    cy: f32,
    size: f32,
    rotation: f32,
}

#[derive(Clone, Debug, Serialize)]
struct HandPayload {
    roi: RoiPayload,
    landmarks: [[f32; 3]; 21],
    score: f32,
    handedness: &'static str,
}

#[derive(Clone, Debug, Serialize)]
struct FramePayload {
    session: u64,
    image: String,
    width: u32,
    height: u32,
    hand: Option<HandPayload>,
    gesture: Option<Gesture>,
    actions: Vec<Action>,
    fps: f32,
}

fn hand_payload(result: Option<&HandResult>) -> Option<HandPayload> {
    result.map(|h| HandPayload {
        roi: RoiPayload {
            cx: h.roi.cx,
            cy: h.roi.cy,
            size: h.roi.size,
            rotation: h.roi.rotation,
        },
        landmarks: h.landmarks,
        score: h.score,
        handedness: if h.right_prob >= 0.5 {
            "Droite"
        } else {
            "Gauche"
        },
    })
}

fn encode_jpeg(frame: &RgbFrame) -> Result<String, String> {
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 70)
        .encode(
            &frame.data,
            frame.width,
            frame.height,
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| format!("encodage JPEG : {e}"))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

/// Une source simulable : l'inférence s'exécute sur chaque frame, même lorsque l'UI est lente.
trait Source: Send {
    fn next(&mut self) -> Result<(RgbFrame, Option<HandResult>), String>;
}

struct RealSource {
    camera: Camera,
    tracker: OnnxHandTracker,
}

impl RealSource {
    fn open(index: Option<u32>) -> Result<Self, String> {
        // Charger les modèles d'abord : une erreur de configuration reste lisible même sans webcam.
        let tracker = OnnxHandTracker::new(&default_models_dir()).map_err(|e| e.to_string())?;
        let camera = Camera::open(index, 640, 480, 30).map_err(|e| e.to_string())?;
        Ok(Self { camera, tracker })
    }
}

impl Source for RealSource {
    fn next(&mut self) -> Result<(RgbFrame, Option<HandResult>), String> {
        let frame = self.camera.frame().map_err(|e| e.to_string())?;
        let result = self.tracker.detect(&frame).map_err(|e| e.to_string())?;
        Ok((frame, result))
    }
}

/// `send` retourne false si le destinataire a fermé ; aucun événement n'est mis en file alors.
fn capture_loop<S: Source>(
    mut source: S,
    stopped: &AtomicBool,
    pending: &AtomicBool,
    session: u64,
    mut send: impl FnMut(FramePayload) -> bool,
) -> Result<(), String> {
    let mut engine = Engine::new(Config::default(), LogBackend::default());
    let mut last_frame: Option<Instant> = None;
    let mut last_sent = Instant::now() - FRAME_EMIT_INTERVAL;
    let mut actions = Vec::new();
    while !stopped.load(Ordering::Acquire) {
        let (frame, hand) = source.next()?;
        if stopped.load(Ordering::Acquire) {
            break;
        }
        actions.extend(
            engine
                .on_frame(hand.as_ref().map(|h| &h.landmarks))
                .map_err(|e| format!("moteur : {e}"))?,
        );
        // Garder un journal borné en cas de lenteur du frontend (mouvements répétitifs).
        if actions.len() > 32 {
            actions.drain(..actions.len() - 32);
        }
        let now = Instant::now();
        let fps = last_frame.map_or(0.0, |t| 1.0 / now.duration_since(t).as_secs_f32().max(1e-6));
        last_frame = Some(now);
        if now.duration_since(last_sent) < FRAME_EMIT_INTERVAL
            || pending.swap(true, Ordering::AcqRel)
        {
            continue;
        }
        last_sent = now;
        let payload = FramePayload {
            session,
            image: encode_jpeg(&frame)?,
            width: frame.width,
            height: frame.height,
            hand: hand_payload(hand.as_ref()),
            gesture: engine.current_gesture(),
            actions: std::mem::take(&mut actions),
            fps,
        };
        if !send(payload) {
            return Err("échec de l'envoi au viewer (fenêtre fermée ?)".into());
        }
    }
    Ok(())
}

struct Worker {
    stop: Arc<AtomicBool>,
    pending: Arc<AtomicBool>,
    session: u64,
    handle: JoinHandle<()>,
}

pub struct VisionController {
    worker: Mutex<Option<Worker>>,
    status: Arc<Mutex<Status>>,
    next_session: AtomicU64,
}

impl Default for VisionController {
    fn default() -> Self {
        Self {
            worker: Mutex::new(None),
            status: Arc::new(Mutex::new(Status::new(Phase::Stopped, None))),
            next_session: AtomicU64::new(1),
        }
    }
}

impl VisionController {
    fn status(&self) -> Status {
        self.status.lock().expect("status lock").clone()
    }

    fn start<S: Source + 'static>(
        &self,
        source: impl FnOnce() -> Result<S, String> + Send + 'static,
        send: impl FnMut(FramePayload) -> bool + Send + 'static,
        notify: impl Fn(Status) + Send + 'static,
    ) -> Result<(), String> {
        let mut slot = self.worker.lock().map_err(|e| e.to_string())?;
        if let Some(worker) = slot.as_ref() {
            if !worker.handle.is_finished() {
                return Err("capture déjà active (ou arrêt en cours)".into());
            }
        }
        if let Some(worker) = slot.take() {
            let _ = worker.handle.join();
        }
        let stop = Arc::new(AtomicBool::new(false));
        let pending = Arc::new(AtomicBool::new(false));
        let session = self.next_session.fetch_add(1, Ordering::Relaxed);
        let status = Arc::clone(&self.status);
        let worker_stop = Arc::clone(&stop);
        let worker_pending = Arc::clone(&pending);
        let starting = Status::new(Phase::Starting, None);
        *status.lock().expect("status lock") = starting.clone();
        notify(starting);
        let handle = thread::spawn(move || {
            let result = source().and_then(|source| {
                if worker_stop.load(Ordering::Acquire) {
                    return Ok(());
                }
                let running = Status::new(Phase::Running, None);
                *status.lock().expect("status lock") = running.clone();
                notify(running);
                capture_loop(source, &worker_stop, &worker_pending, session, send)
            });
            let final_status = if worker_stop.load(Ordering::Acquire) {
                Status::new(Phase::Stopped, None)
            } else {
                match result {
                    Ok(()) => Status::new(Phase::Stopped, None),
                    Err(error) => Status::new(Phase::Error, Some(error)),
                }
            };
            *status.lock().expect("status lock") = final_status.clone();
            notify(final_status);
        });
        *slot = Some(Worker {
            stop,
            pending,
            session,
            handle,
        });
        Ok(())
    }

    fn stop(&self, notify: impl Fn(Status)) {
        if let Ok(slot) = self.worker.lock() {
            if let Some(worker) = slot.as_ref() {
                if !worker.handle.is_finished() {
                    worker.stop.store(true, Ordering::Release);
                    let stopping = Status::new(Phase::Stopping, None);
                    *self.status.lock().expect("status lock") = stopping.clone();
                    notify(stopping);
                }
            }
        }
        // Ne pas joindre ici : `Camera::frame()` peut bloquer dans le pilote V4L.
    }

    fn ack(&self, session: u64) {
        if let Ok(slot) = self.worker.lock() {
            if let Some(worker) = slot.as_ref().filter(|w| w.session == session) {
                worker.pending.store(false, Ordering::Release);
            }
        }
    }
}

#[tauri::command]
pub fn start_vision(
    app: AppHandle,
    state: tauri::State<'_, VisionController>,
    index: Option<u32>,
) -> Result<(), String> {
    let send_app = app.clone();
    state.start(
        move || RealSource::open(index),
        move |frame| send_app.emit("vision://frame", frame).is_ok(),
        move |status| {
            let _ = app.emit("vision://status", status);
        },
    )
}

#[tauri::command]
pub fn stop_vision(app: AppHandle, state: tauri::State<'_, VisionController>) {
    state.stop(move |status| {
        let _ = app.emit("vision://status", status);
    });
}

#[tauri::command]
pub fn vision_status(state: tauri::State<'_, VisionController>) -> Status {
    state.status()
}

#[tauri::command]
pub fn acknowledge_frame(state: tauri::State<'_, VisionController>, session: u64) {
    state.ack(session);
}

pub fn stop_on_exit(app: &AppHandle) {
    app.state::<VisionController>().stop(|_| {});
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexora_vision::hand::roi::Roi;
    use std::sync::mpsc;

    struct Fake {
        frames: usize,
        fail: bool,
    }
    impl Source for Fake {
        fn next(&mut self) -> Result<(RgbFrame, Option<HandResult>), String> {
            if self.fail {
                return Err("caméra simulée indisponible".into());
            }
            self.frames += 1;
            let hand = if self.frames == 1 {
                Some(HandResult {
                    landmarks: [[0.5; 3]; 21],
                    score: 0.8,
                    right_prob: 0.9,
                    roi: Roi {
                        cx: 20.0,
                        cy: 10.0,
                        size: 16.0,
                        rotation: 0.5,
                    },
                })
            } else {
                None
            };
            Ok((
                RgbFrame {
                    width: 2,
                    height: 2,
                    data: vec![30; 12],
                },
                hand,
            ))
        }
    }

    #[test]
    fn payload_is_in_pixels_and_absence_is_explicit() {
        let source = Fake {
            frames: 0,
            fail: false,
        };
        let stop = AtomicBool::new(false);
        let pending = AtomicBool::new(false);
        let mut received = vec![];
        let mut calls = 0;
        capture_loop(source, &stop, &pending, 4, |frame| {
            calls += 1;
            received.push(frame);
            pending.store(false, Ordering::Release);
            // Pas de sommeil dans le mock : le plafond 30 fps peut sauter la deuxième émission.
            if calls == 1 {
                stop.store(true, Ordering::Release);
            }
            true
        })
        .unwrap();
        let first = &received[0];
        assert_eq!(first.hand.as_ref().unwrap().roi.cx, 20.0);
        assert_eq!(first.hand.as_ref().unwrap().landmarks.len(), 21);
        assert!(!first.image.is_empty());
        let mut engine = Engine::new(Config::default(), LogBackend::default());
        engine.on_frame(None).unwrap();
        assert_eq!(engine.current_gesture(), None);
        assert!(hand_payload(None).is_none());
    }

    #[test]
    fn missing_hand_is_sent_and_ack_bounds_pending_frames() {
        struct SlowFake(Fake);
        impl Source for SlowFake {
            fn next(&mut self) -> Result<(RgbFrame, Option<HandResult>), String> {
                thread::sleep(Duration::from_millis(70));
                self.0.next()
            }
        }
        let stop = AtomicBool::new(false);
        let pending = AtomicBool::new(false);
        let mut received = vec![];
        capture_loop(
            SlowFake(Fake {
                frames: 0,
                fail: false,
            }),
            &stop,
            &pending,
            7,
            |frame| {
                received.push(frame);
                pending.store(false, Ordering::Release);
                if received.len() == 2 {
                    stop.store(true, Ordering::Release);
                }
                true
            },
        )
        .unwrap();
        assert!(received[0].hand.is_some());
        assert!(received[1].hand.is_none());
        assert_eq!(received[1].gesture, None);
        assert_eq!(received[1].session, 7);
    }

    #[test]
    fn start_stop_idempotent_and_errors_reported() {
        let controller = VisionController::default();
        let (tx, rx) = mpsc::channel();
        controller
            .start(
                || -> Result<Fake, String> { Err("modèles absents".into()) },
                |_| true,
                move |s| {
                    tx.send(s).unwrap();
                },
            )
            .unwrap();
        assert_eq!(rx.recv().unwrap().phase, Phase::Starting);
        assert_eq!(rx.recv().unwrap().phase, Phase::Error);
        assert_eq!(
            controller.status().error.as_deref(),
            Some("modèles absents")
        );
        controller.stop(|_| {});
        controller
            .worker
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .handle
            .join()
            .unwrap();
        let (tx, rx) = mpsc::channel();
        controller
            .start(
                || {
                    Ok(Fake {
                        frames: 0,
                        fail: true,
                    })
                },
                |_| true,
                move |s| {
                    tx.send(s).unwrap();
                },
            )
            .unwrap();
        assert_eq!(rx.recv().unwrap().phase, Phase::Starting);
        assert_eq!(rx.recv().unwrap().phase, Phase::Running);
        assert_eq!(rx.recv().unwrap().phase, Phase::Error);
        assert!(controller
            .status()
            .error
            .unwrap()
            .contains("caméra simulée"));
        controller.stop(|_| {});
    }

    #[test]
    fn active_capture_cannot_be_started_twice_and_stops_without_joining() {
        let controller = VisionController::default();
        let (tx, rx) = mpsc::channel();
        controller
            .start(
                move || {
                    rx.recv().unwrap();
                    Ok(Fake {
                        frames: 0,
                        fail: false,
                    })
                },
                |_| true,
                |_| {},
            )
            .unwrap();
        assert!(controller
            .start(
                || Ok(Fake {
                    frames: 0,
                    fail: false
                }),
                |_| true,
                |_| {}
            )
            .is_err());
        controller.stop(|_| {});
        controller.stop(|_| {});
        tx.send(()).unwrap();
        let worker = controller.worker.lock().unwrap().take().unwrap();
        worker.handle.join().unwrap();
        assert_eq!(controller.status().phase, Phase::Stopped);
    }
}
