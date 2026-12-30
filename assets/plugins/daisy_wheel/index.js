// Built-in-Plugin: Typenrad-Renderer ("daisy-wheel", Spec 022 §3)
// Streng ereignisgesteuert über ctx.mechanics.registerRenderer (0 % Idle-Last).

export function register(ctx) {
  let wheelAngle = 0;
  let lastKeyAt = 0;

  const dispose = ctx.mechanics.registerRenderer("daisy-wheel", (c, width, height, strikes, now) => {
    const cx = width * 0.5;
    const cy = height - 22;
    const outerR = Math.min(height * 0.58, 92);
    const hubR = outerR * 0.22;
    const spokes = 32;

    // Nur bei aktivem Anschlag Winkel aktualisieren
    let hammerPulse = 0;
    for (const s of strikes || []) {
      const elapsed = now - s.start;
      if (elapsed >= 0 && elapsed < 180) {
        if (s.start > lastKeyAt) {
          lastKeyAt = s.start;
          const seed = ((s.event?.strikeX || s.offsetX || 0) * 13.37) % (Math.PI * 2);
          wheelAngle = seed;
        }
        const t = elapsed / 180;
        hammerPulse = Math.max(hammerPulse, Math.sin(t * Math.PI));
      }
    }

    c.save();
    c.translate(cx, cy);
    c.rotate(wheelAngle);

    // Äußerer Typen-Kranz
    c.strokeStyle = "rgba(48, 42, 36, 0.72)";
    c.lineWidth = 1.6;
    c.beginPath();
    c.arc(0, 0, outerR, 0, Math.PI * 2);
    c.stroke();

    // Speichen & Typen-Blättchen
    for (let i = 0; i < spokes; i += 1) {
      const a = (i / spokes) * Math.PI * 2;
      const x1 = Math.cos(a) * hubR;
      const y1 = Math.sin(a) * hubR;
      const x2 = Math.cos(a) * outerR;
      const y2 = Math.sin(a) * outerR;
      c.strokeStyle = "rgba(82, 72, 62, 0.55)";
      c.lineWidth = 1.4;
      c.beginPath();
      c.moveTo(x1, y1);
      c.lineTo(x2, y2);
      c.stroke();

      c.fillStyle = "rgba(38, 34, 30, 0.85)";
      c.beginPath();
      c.arc(x2, y2, 3.0, 0, Math.PI * 2);
      c.fill();
    }

    // Nabe
    c.fillStyle = "#5a5248";
    c.beginPath();
    c.arc(0, 0, hubR, 0, Math.PI * 2);
    c.fill();
    c.strokeStyle = "rgba(220, 200, 165, 0.55)";
    c.lineWidth = 1.2;
    c.stroke();
    c.restore();

    // Hammer-Anschlag oben auf 12 Uhr
    if (hammerPulse > 0.01) {
      const hy = cy - outerR - 14 + hammerPulse * 14;
      c.save();
      c.fillStyle = `rgba(181, 71, 8, ${0.35 + hammerPulse * 0.6})`;
      c.fillRect(cx - 5, hy - 14, 10, 14);
      c.restore();
    }
  });

  return () => dispose?.();
}
