const STRIKE_DURATION_MS = 220;

/**
 * 60-FPS-Canvas-Mechanik-Overlay mit 0 % CPU-Last im Ruhezustand.
 * `requestAnimationFrame` startet nur bei Tastendruck und schläft automatisch wieder ein.
 */
export function createMechanicsEngine(canvasEl, paperEl) {
  let enabled = true;
  let recoilEnabled = true;
  let rafId = null;
  let activeStrikes = [];
  let recoilTimer = null;
  const customRenderers = new Map();

  function resize() {
    if (!canvasEl) return;
    const dpr = window.devicePixelRatio || 1;
    const width = canvasEl.clientWidth || window.innerWidth;
    const height = canvasEl.clientHeight || 160;
    if (canvasEl.width !== Math.round(width * dpr) || canvasEl.height !== Math.round(height * dpr)) {
      canvasEl.width = Math.round(width * dpr);
      canvasEl.height = Math.round(height * dpr);
    }
  }

  function clearCanvas(ctx, width, height) {
    ctx.clearRect(0, 0, width, height);
  }

  function drawDefaultTypebar(ctx, width, height, strike, progress) {
    // Sanfter schneller Schlag nach oben + gedämpfter Rücksprung
    const travel = progress < 0.28
      ? Math.sin((progress / 0.28) * (Math.PI * 0.5))
      : Math.cos(((progress - 0.28) / 0.72) * (Math.PI * 0.5));
    const clamped = Math.max(0, travel);
    const fade = 1 - progress * 0.72;

    const pivotX = width * 0.5 + (strike.offsetX - width * 0.5) * 0.28;
    const pivotY = height + 18;
    const targetX = strike.offsetX;
    const targetY = Math.max(12, height - (height - 16) * (0.28 + clamped * 0.72));

    ctx.save();
    ctx.globalAlpha = 0.58 * fade;

    // Hebelarm
    const dx = targetX - pivotX;
    const dy = targetY - pivotY;
    const len = Math.hypot(dx, dy) || 1;
    const nx = -dy / len;
    const ny = dx / len;

    const grad = ctx.createLinearGradient(pivotX, pivotY, targetX, targetY);
    grad.addColorStop(0, "rgba(70, 62, 54, 0.35)");
    grad.addColorStop(0.6, "rgba(170, 146, 108, 0.85)");
    grad.addColorStop(1, "rgba(220, 198, 152, 0.95)");

    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.moveTo(pivotX - nx * 4.5, pivotY - ny * 4.5);
    ctx.lineTo(pivotX + nx * 4.5, pivotY + ny * 4.5);
    ctx.lineTo(targetX + nx * 1.8, targetY + ny * 1.8);
    ctx.lineTo(targetX - nx * 1.8, targetY - ny * 1.8);
    ctx.closePath();
    ctx.fill();

    // Typenkopf am Einschlagpunkt
    ctx.fillStyle = "rgba(52, 46, 40, 0.9)";
    ctx.beginPath();
    ctx.arc(targetX, targetY, 3.2, 0, Math.PI * 2);
    ctx.fill();

    if (progress > 0.2 && progress < 0.45) {
      const pulse = 1 - Math.abs(progress - 0.32) / 0.13;
      ctx.strokeStyle = `rgba(214, 178, 114, ${0.42 * pulse})`;
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(targetX, targetY, 6 + pulse * 10, 0, Math.PI * 2);
      ctx.stroke();
    }

    ctx.restore();
  }

  function frame(now) {
    if (!canvasEl) {
      rafId = null;
      return;
    }
    resize();
    const dpr = window.devicePixelRatio || 1;
    const width = canvasEl.width / dpr;
    const height = canvasEl.height / dpr;
    const ctx = canvasEl.getContext("2d");

    ctx.save();
    ctx.scale(dpr, dpr);
    clearCanvas(ctx, width, height);

    activeStrikes = activeStrikes.filter((s) => now - s.start < STRIKE_DURATION_MS);

    for (const strike of activeStrikes) {
      const progress = Math.min(1, (now - strike.start) / STRIKE_DURATION_MS);
      if (customRenderers.size === 0) {
        drawDefaultTypebar(ctx, width, height, strike, progress);
      } else {
        for (const fn of customRenderers.values()) {
          try {
            fn(ctx, strike.event, { width, height, progress, strike });
          } catch {
            // Fehlerhafte Plugin-Renderer dürfen das Overlay nicht stoppen
          }
        }
      }
    }

    ctx.restore();

    if (activeStrikes.length > 0 && enabled) {
      rafId = requestAnimationFrame(frame);
    } else {
      ctx.save();
      ctx.scale(dpr, dpr);
      clearCanvas(ctx, width, height);
      ctx.restore();
      rafId = null;
    }
  }

  function triggerRecoil() {
    if (!paperEl || !recoilEnabled || !enabled) return;
    paperEl.classList.remove("is-recoil");
    void paperEl.offsetWidth;
    paperEl.classList.add("is-recoil");
    if (recoilTimer) clearTimeout(recoilTimer);
    recoilTimer = setTimeout(() => {
      paperEl.classList.remove("is-recoil");
    }, 75);
  }

  function triggerKey({ kind = "char", strikeX } = {}) {
    if (!enabled) return;
    if (kind === "enter") {
      triggerRecoil();
    }
    if (!canvasEl) return;

    const width = canvasEl.clientWidth || window.innerWidth;
    const fallbackX = width * (0.36 + Math.random() * 0.28);
    const offsetX =
      typeof strikeX === "number" && Number.isFinite(strikeX)
        ? Math.max(width * 0.16, Math.min(width * 0.84, strikeX))
        : fallbackX;

    activeStrikes.push({
      start: performance.now(),
      offsetX,
      event: { kind, strikeX: offsetX },
    });
    if (activeStrikes.length > 6) {
      activeStrikes.shift();
    }

    if (rafId === null) {
      rafId = requestAnimationFrame(frame);
    }
  }

  function setConfig({ enabled: nextEnabled, recoilEnabled: nextRecoil } = {}) {
    if (nextEnabled !== undefined) {
      enabled = Boolean(nextEnabled);
      if (!enabled) {
        activeStrikes = [];
        if (rafId !== null) {
          cancelAnimationFrame(rafId);
          rafId = null;
        }
        if (canvasEl) {
          const ctx = canvasEl.getContext("2d");
          ctx?.clearRect(0, 0, canvasEl.width, canvasEl.height);
        }
      }
    }
    if (nextRecoil !== undefined) {
      recoilEnabled = Boolean(nextRecoil);
    }
  }

  function registerRenderer(id, fn) {
    if (!id || typeof fn !== "function") {
      throw new Error("registerRenderer benötigt 'id' und eine Callback-Funktion.");
    }
    customRenderers.set(id, fn);
    return () => {
      if (customRenderers.get(id) === fn) {
        customRenderers.delete(id);
      }
    };
  }

  window.addEventListener("resize", () => {
    if (activeStrikes.length > 0) resize();
  });

  return {
    triggerKey,
    setConfig,
    registerRenderer,
    hasActiveLoop: () => rafId !== null,
  };
}
