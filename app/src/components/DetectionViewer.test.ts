import { expect, test } from 'bun:test';
import { paint } from './DetectionViewer';
import type { Frame } from './geometry';

// Faux contexte minimal : vérifie les commandes canvas sans ouvrir une webcam/WebKit.
test('image, ROI et 21 landmarks utilisent la même transformation miroir', () => {
  const trace: [string, ...number[]][] = [];
  const ctx = {
    canvas: { width: 960, height: 600 },
    clearRect() {}, fillRect() {}, beginPath() {}, closePath() {}, stroke() {}, fill() {}, save() {}, restore() {},
    translate(x: number, y: number) { trace.push(['translate', x, y]); },
    scale(x: number, y: number) { trace.push(['scale', x, y]); },
    drawImage(_image: unknown, ...args: number[]) { trace.push(['image', ...args]); },
    moveTo(x: number, y: number) { trace.push(['move', x, y]); },
    lineTo(x: number, y: number) { trace.push(['line', x, y]); },
    arc(x: number, y: number) { trace.push(['arc', x, y]); },
  } as unknown as CanvasRenderingContext2D;
  const frame: Frame = {
    session: 1, image: '', width: 640, height: 480, gesture: 'point', fps: 20, actions: [],
    hand: { roi: { cx: 100, cy: 100, size: 20, rotation: 0 }, score: 0.8, handedness: 'Droite',
      landmarks: Array.from({ length: 21 }, () => [100 / 640, 100 / 480, 0] as [number, number, number]) },
  };
  paint(ctx, {} as CanvasImageSource, frame, { roi: true, points: true, skeleton: true, mirror: true });
  expect(trace.find(([kind]) => kind === 'translate')).toEqual(['translate', 880, 0]);
  expect(trace.find(([kind]) => kind === 'scale')).toEqual(['scale', -1.25, 1.25]);
  expect(trace.find(([kind]) => kind === 'image')).toEqual(['image', 0, 0, 640, 480]);
  // Premier coin de ROI : (90,90) => x = 80 + (640-90)*1.25, y=112.5.
  expect(trace.find(([kind]) => kind === 'move')).toEqual(['move', 767.5, 112.5]);
  expect(trace.filter(([kind]) => kind === 'arc')).toHaveLength(21);
  expect(trace.filter(([kind]) => kind === 'arc')[0]).toEqual(['arc', 755, 125]);
  expect(trace.filter(([kind]) => kind === 'line')).toHaveLength(3 + 21);
});
