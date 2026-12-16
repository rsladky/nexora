import { test, expect } from 'bun:test';
import { BONES, roiCorners, viewTransform } from './geometry';

test('ROI rotatée en pixels image : 4 coins dans le bon ordre', () => {
  expect(roiCorners({ cx: 50, cy: 40, size: 20, rotation: 0 })).toEqual([[40, 30], [60, 30], [60, 50], [40, 50]]);
  const corners = roiCorners({ cx: 50, cy: 40, size: 20, rotation: Math.PI / 2 });
  expect(corners[0][0]).toBeCloseTo(60);
  expect(corners[0][1]).toBeCloseTo(30);
});

test('miroir et letterbox appliqués aux image/overlays, squelette à 21 arêtes', () => {
  const normal = viewTransform(640, 480, 960, 600, false);
  const mirror = viewTransform(640, 480, 960, 600, true);
  expect(normal.scale).toBe(1.25);
  expect(normal.left).toBe(80);
  expect(normal.point([0, 0])).toEqual([80, 0]);
  expect(mirror.point([0, 0])).toEqual([880, 0]);
  expect(mirror.point([320, 240])).toEqual(normal.point([320, 240]));
  expect(BONES).toHaveLength(21);
  expect(BONES.every(([a, b]) => a < 21 && b < 21)).toBe(true);
});
