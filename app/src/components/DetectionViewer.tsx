import { useEffect, useRef } from 'react';
import { BONES, roiCorners, viewTransform, type Frame, type Point } from './geometry';

export type OverlayOptions = { roi: boolean; points: boolean; skeleton: boolean; mirror: boolean };

export function paint(ctx: CanvasRenderingContext2D, image: CanvasImageSource, frame: Frame, options: OverlayOptions) {
  const { width, height } = ctx.canvas;
  ctx.clearRect(0, 0, width, height);
  ctx.fillStyle = '#101723';
  ctx.fillRect(0, 0, width, height);
  const transform = viewTransform(frame.width, frame.height, width, height, options.mirror);
  ctx.save();
  ctx.translate(transform.left + (options.mirror ? frame.width * transform.scale : 0), transform.top);
  ctx.scale(options.mirror ? -transform.scale : transform.scale, transform.scale);
  ctx.drawImage(image, 0, 0, frame.width, frame.height);
  ctx.restore();
  const hand = frame.hand;
  if (!hand) return;
  const xy = (p: Point) => transform.point(p);
  const landmark = (i: number): Point => [hand.landmarks[i][0] * frame.width, hand.landmarks[i][1] * frame.height];
  if (options.roi) {
    const corners = roiCorners(hand.roi);
    ctx.beginPath();
    corners.forEach((corner, i) => { const [x, y] = xy(corner); if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y); });
    ctx.closePath();
    ctx.lineWidth = 2;
    ctx.strokeStyle = '#facc15';
    ctx.stroke();
  }
  if (options.skeleton) {
    ctx.strokeStyle = '#41e3db';
    ctx.lineWidth = 2;
    for (const [a, b] of BONES) {
      const [ax, ay] = xy(landmark(a)); const [bx, by] = xy(landmark(b));
      ctx.beginPath(); ctx.moveTo(ax, ay); ctx.lineTo(bx, by); ctx.stroke();
    }
  }
  if (options.points) {
    ctx.fillStyle = '#ff6882';
    for (let i = 0; i < 21; i++) {
      const [x, y] = xy(landmark(i));
      ctx.beginPath(); ctx.arc(x, y, 3.5, 0, Math.PI * 2); ctx.fill();
    }
  }
}

export default function DetectionViewer({ frame, options }: { frame: Frame | null; options: OverlayOptions }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const sequence = useRef(0);
  useEffect(() => {
    const element = canvas.current;
    if (!element) return;
    const id = ++sequence.current;
    if (!frame) {
      const ctx = element.getContext('2d');
      if (ctx) { ctx.fillStyle = '#101723'; ctx.fillRect(0, 0, element.width, element.height); }
      return;
    }
    // Une image précédente peut finir de décoder après la suivante : seul le dernier id peint.
    const img = new Image();
    img.onload = () => {
      if (id !== sequence.current || !canvas.current) return;
      const ctx = canvas.current.getContext('2d');
      if (ctx) paint(ctx, img, frame, options);
    };
    img.src = `data:image/jpeg;base64,${frame.image}`;
    return () => { sequence.current++; img.onload = null; img.src = ''; };
  }, [frame, options]);
  return <canvas ref={canvas} width={960} height={600} aria-label="Flux caméra avec ROI de suivi et landmarks" />;
}
