import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import DetectionViewer, { type OverlayOptions } from './components/DetectionViewer';
import type { Frame } from './components/geometry';

type Status = { phase: 'stopped' | 'starting' | 'running' | 'stopping' | 'error'; error: string | null };
const initial: Status = { phase: 'stopped', error: null };
const labels: Record<Status['phase'], string> = {
  stopped: 'Arrêté', starting: 'Chargement caméra et modèles…', running: 'Capture en cours',
  stopping: 'Arrêt en cours…', error: 'Erreur',
};

export default function App() {
  const [status, setStatus] = useState<Status>(initial);
  const [frame, setFrame] = useState<Frame | null>(null);
  const [camera, setCamera] = useState('1');
  const [options, setOptions] = useState<OverlayOptions>({ roi: true, points: true, skeleton: true, mirror: true });
  const [actions, setActions] = useState<string[]>([]);
  useEffect(() => {
    let active = true;
    let cleanup: (() => void)[] = [];
    // Installer les deux listeners avant la consultation initiale du statut.
    void Promise.all([
      listen<Frame>('vision://frame', ({ payload }) => {
        if (!active) return;
        // Un seul événement image en attente côté Rust ; l'ack est propre à cette session.
        void invoke('acknowledge_frame', { session: payload.session }).catch(() => {});
        setFrame(payload);
        if (payload.actions.length) setActions(previous => [...payload.actions.map(a => JSON.stringify(a)), ...previous].slice(0, 15));
      }),
      listen<Status>('vision://status', ({ payload }) => {
        if (!active) return;
        setStatus(payload);
        if (payload.phase !== 'running') setFrame(null);
      }),
    ]).then(unlisteners => {
      if (!active) unlisteners.forEach(fn => fn()); else cleanup = unlisteners;
      return invoke<Status>('vision_status');
    }).then(value => { if (active) setStatus(value); }).catch(error => {
      if (active) setStatus({ phase: 'error', error: String(error) });
    });
    return () => { active = false; cleanup.forEach(fn => fn()); };
  }, []);

  async function start() {
    setFrame(null); setActions([]);
    setStatus({ phase: 'starting', error: null });
    const index = camera.trim() === '' ? null : Number(camera);
    if (index !== null && (!Number.isInteger(index) || index < 0)) {
      setStatus({ phase: 'error', error: 'Index caméra : entier positif ou vide pour la sélection automatique.' });
      return;
    }
    try { await invoke('start_vision', { index }); }
    catch (error) { setStatus({ phase: 'error', error: String(error) }); }
  }
  async function stop() {
    setStatus({ phase: 'stopping', error: null });
    try { await invoke('stop_vision'); }
    catch (error) { setStatus({ phase: 'error', error: String(error) }); }
  }
  const toggle = (key: keyof OverlayOptions) => setOptions(prev => ({ ...prev, [key]: !prev[key] }));
  return <main>
    <header><h1>Nexora <small>Détection native · POC</small></h1><p>Caméra → ONNX → moteur Rust → journal local. Aucune action système exécutée.</p></header>
    <section className="controls">
      <label>Index caméra <input type="text" inputMode="numeric" value={camera} onChange={event => setCamera(event.target.value)} disabled={status.phase === 'running' || status.phase === 'starting' || status.phase === 'stopping'} placeholder="Auto" /></label>
      <button onClick={start} disabled={status.phase === 'running' || status.phase === 'starting' || status.phase === 'stopping'}>Démarrer</button>
      <button onClick={stop} disabled={status.phase === 'stopped' || status.phase === 'stopping' || status.phase === 'error'}>Arrêter</button>
      <span role="status">{labels[status.phase]}</span>
    </section>
    {status.error && <p role="alert" className="error">{status.error}</p>}
    <section className="viewer">
      <div className="preview"><DetectionViewer frame={frame} options={options} />{!frame && <span className="placeholder">{labels[status.phase]}</span>}</div>
      <aside>
        <h2>Superpositions</h2>
        {([['roi', 'ROI de suivi'], ['points', '21 points'], ['skeleton', 'Squelette'], ['mirror', 'Miroir']] as const).map(([key, title]) =>
          <label key={key}><input type="checkbox" checked={options[key]} onChange={() => toggle(key)} /> {title}</label>)}
        <h2>Détection</h2>
        <dl><dt>Geste stabilisé</dt><dd>{frame?.gesture ?? '—'}</dd>
          <dt>Latéralité</dt><dd>{frame?.hand?.handedness ?? '—'}</dd>
          <dt>Confiance</dt><dd>{frame?.hand ? `${(frame.hand.score * 100).toFixed(0)} %` : '—'}</dd>
          <dt>FPS capture</dt><dd>{frame ? frame.fps.toFixed(1) : '—'}</dd></dl>
        <h2>Actions journalisées</h2>
        <ol aria-label="Dernières actions">{actions.map((action, i) => <li key={i}>{action}</li>)}</ol>
      </aside>
    </section>
  </main>;
}
