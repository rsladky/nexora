export type Point = [number, number];
export type Roi = { cx: number; cy: number; size: number; rotation: number };
export type Hand = { roi: Roi; landmarks: [number, number, number][]; score: number; handedness: string };
export type Frame = {
  session: number; image: string; width: number; height: number; hand: Hand | null;
  gesture: string | null; actions: unknown[]; fps: number;
};

// Connexions MediaPipe : poignet, pouce, index, majeur, annulaire, auriculaire (21 arêtes).
export const BONES: Point[] = [
  [0, 1], [1, 2], [2, 3], [3, 4], [0, 5], [5, 6], [6, 7], [7, 8],
  [5, 9], [9, 10], [10, 11], [11, 12], [9, 13], [13, 14], [14, 15], [15, 16],
  [13, 17], [0, 17], [17, 18], [18, 19], [19, 20],
];

export function roiCorners(r: Roi): Point[] {
  const s = Math.sin(r.rotation), c = Math.cos(r.rotation), half = r.size / 2;
  return [[-half, -half], [half, -half], [half, half], [-half, half]].map(([x, y]) =>
    [r.cx + x * c - y * s, r.cy + x * s + y * c]);
}

export function viewTransform(width: number, height: number, canvasWidth: number, canvasHeight: number, mirror: boolean) {
  const scale = Math.min(canvasWidth / width, canvasHeight / height);
  const left = (canvasWidth - width * scale) / 2;
  const top = (canvasHeight - height * scale) / 2;
  return {
    scale, left, top,
    // Appliquée à l'image ET aux overlays, jamais aux étiquettes HTML.
    point: ([x, y]: Point): Point => [left + (mirror ? width - x : x) * scale, top + y * scale],
  };
}
