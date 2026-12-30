const STRIKE_DURATION_MS = 220;

function buildThemeAssetUrl(themeBaseUrl, themeId, relPath) {
  if (!relPath) return "";
  const trimmed = String(relPath).trim();
  if (/^(https?:|data:|sm-theme:)/i.test(trimmed)) return trimmed;
  if (!themeBaseUrl || !themeId) return "";
  const cleanRel = trimmed.replace(/^\.?\//, "");
  return `${themeBaseUrl.replace(/\/+$/, "")}/${encodeURIComponent(themeId)}/${cleanRel
    .split("/")
    .map((s) => encodeURIComponent(s))
    .join("/")}`;
}

/**
 * 60-FPS-Canvas-Mechanik-Engine 2.0 (0 % CPU-Last im Ruhezustand).
 * Unterstützt Chassis-Blenden, tipp-gekoppelte Zahnräder (mit Übersetzungsverhältnis & fixem Schatten),
 * WebP/SVG-Sprite-Sheet-Typenhebel, Sci-Fi-Laser-Modus mit Nachglühen sowie Plugin-Renderer.
 */
export function createMechanicsEngine(canvasEl, paperEl) {
  let enabled = true;
  let recoilEnabled = true;
  let reducedEffects = false;
  let rafId = null;
  let lastFrameTime = null;
  let activeStrikes = [];
  let activeLasers = [];
  let recoilTimer = null;
  let gearVelocity = 0; // rad/s Referenz-Geschwindigkeit für 24-Zahn-Zahnrad
  let gearBaseAngle = 0;
  let themeSpec = null;
  const imageCache = new Map();
  const customRenderers = new Map();

  function loadImage(url, onLoad) {
    if (!url) return null;
    const cached = imageCache.get(url);
    if (cached) return cached.complete && cached.naturalWidth > 0 ? cached : null;
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => {
      onLoad?.();
    };
    img.onerror = () => {
      // silent fallback
    };
    img.src = url;
    imageCache.set(url, img);
    return img.complete && img.naturalWidth > 0 ? img : null;
  }

  function resize() {
    if (!canvasEl) return;
    const dpr = window.devicePixelRatio || 1;
    const width = canvasEl.clientWidth || window.innerWidth;
    const height = canvasEl.clientHeight || 180;
    if (canvasEl.width !== Math.round(width * dpr) || canvasEl.height !== Math.round(height * dpr)) {
      canvasEl.width = Math.round(width * dpr);
      canvasEl.height = Math.round(height * dpr);
    }
  }

  function clearCanvas(ctx, width, height) {
    ctx.clearRect(0, 0, width, height);
  }

  function getMechanicsMode() {
    const mode = String(themeSpec?.mechanicsConfig?.mode || "typebar").toLowerCase();
    if (mode === "laser" || mode === "none") return mode;
    return "typebar";
  }

  function hasIdleGears() {
    if (!enabled || reducedEffects || document.hidden) return false;
    const gears = themeSpec?.mechanicsConfig?.gears || [];
    return gears.some((g) => Number(g.idle_rpm) > 0);
  }

  function getChassisRect(width, height) {
    const rel = themeSpec?.mechanicsConfig?.chassis_image;
    if (!rel) return null;
    const url = buildThemeAssetUrl(themeSpec.themeBaseUrl, themeSpec.themeId, rel);
    const img = loadImage(url, drawSingleFrame);
    if (!img) return null;
    // Verzerrungsfreie Skalierung: Seitenverhältnis exakt bewahren (auch im Vollbildmodus!)
    const aspect = img.naturalWidth / Math.max(1, img.naturalHeight);
    let drawH = Math.min(height, 200);
    let drawW = drawH * aspect;
    if (drawW > width * 1.04) {
      drawW = width * 1.04;
      drawH = drawW / Math.max(0.01, aspect);
    }
    const dx = (width - drawW) * 0.5;
    const dy = height - drawH;
    return { img, dx, dy, drawW, drawH };
  }

  function drawGearsLayer(ctx, width, height, layerName) {
    const gears = themeSpec?.mechanicsConfig?.gears;
    if (!Array.isArray(gears) || gears.length === 0) return;

    const hasChassis = Boolean(themeSpec?.mechanicsConfig?.chassis_image);
    const chassis = hasChassis ? getChassisRect(width, height) : null;
    if (hasChassis && !chassis) return;
    const ref = chassis || { dx: 0, dy: 0, drawW: width, drawH: height };

    for (const gear of gears) {
      const targetLayer = gear.layer === "front" ? "front" : "behind";
      if (targetLayer !== layerName) continue;
      const url = buildThemeAssetUrl(themeSpec.themeBaseUrl, themeSpec.themeId, gear.image);
      const img = loadImage(url, drawSingleFrame);
      if (!img) continue;

      const cx = ref.dx + (Number(gear.x) || 0.5) * ref.drawW;
      const cy = ref.dy + (Number(gear.y) || 0.9) * ref.drawH;
      const scale = Number(gear.scale) || 1.0;
      const teeth = Math.max(4, Number(gear.teeth) || 24);
      const dir = Number(gear.direction) < 0 ? -1 : 1;
      const ratio = 24 / teeth;
      const angle = gearBaseAngle * ratio * dir;
      const baseSize = Math.min(180, Math.max(36, Math.min(ref.drawW, ref.drawH) * 0.68)) * scale;
      const imgAspect = img.naturalWidth / Math.max(1, img.naturalHeight);
      const drawW = imgAspect >= 1 ? baseSize : baseSize * imgAspect;
      const drawH = imgAspect >= 1 ? baseSize / imgAspect : baseSize;

      // Physikalischer Schatten wird vor dem Rotieren gesetzt (dreht sich nicht mit!)
      ctx.save();
      ctx.shadowColor = "rgba(0, 0, 0, 0.52)";
      ctx.shadowBlur = 10;
      ctx.shadowOffsetX = 3;
      ctx.shadowOffsetY = 5;
      ctx.translate(cx, cy);
      ctx.rotate(angle);
      ctx.drawImage(img, -drawW * 0.5, -drawH * 0.5, drawW, drawH);
      ctx.restore();
    }
  }

  function drawChassis(ctx, width, height) {
    const rect = getChassisRect(width, height);
    if (!rect) return;
    ctx.save();
    ctx.drawImage(rect.img, rect.dx, rect.dy, rect.drawW, rect.drawH);
    ctx.restore();
  }

  function drawSpriteTypebar(ctx, width, height, strike, now) {
    const cfg = themeSpec?.mechanicsConfig;
    if (!cfg?.typebar_sprite) return false;
    const url = buildThemeAssetUrl(themeSpec.themeBaseUrl, themeSpec.themeId, cfg.typebar_sprite);
    const img = loadImage(url, drawSingleFrame);
    if (!img) return false;

    const frames = Math.max(2, Math.floor(Number(cfg.frames) || 8));
    const strikeMs = Math.max(15, Number(cfg.strike_ms) || 35);
    const returnMs = Math.max(30, Number(cfg.return_ms) || 95);
    const elapsed = now - strike.start;
    if (elapsed > strikeMs + returnMs) return true;

    let frameIdx;
    if (elapsed <= strikeMs) {
      const t = elapsed / strikeMs;
      frameIdx = Math.min(frames - 1, Math.floor(t * frames));
    } else {
      const t = (elapsed - strikeMs) / returnMs;
      frameIdx = Math.max(0, frames - 1 - Math.floor(t * frames));
    }

    const fw = img.naturalWidth / frames;
    const fh = img.naturalHeight;
    const pivotXRatio = Number.isFinite(Number(cfg.pivot_x)) ? Number(cfg.pivot_x) : 0.5;
    const pivotYRatio = Number.isFinite(Number(cfg.pivot_y)) ? Number(cfg.pivot_y) : 0.92;
    const drawH = Math.min(height * 0.96, 172);
    const drawW = drawH * (fw / Math.max(1, fh));

    const centerX = width * 0.5;
    const norm = Math.max(-1, Math.min(1, (strike.offsetX - centerX) / (width * 0.36)));
    const angle = norm * 0.42;

    ctx.save();
    ctx.translate(centerX + norm * 48, height + 6);
    ctx.rotate(angle);
    ctx.drawImage(
      img,
      frameIdx * fw,
      0,
      fw,
      fh,
      -drawW * pivotXRatio,
      -drawH * pivotYRatio,
      drawW,
      drawH,
    );
    ctx.restore();
    return true;
  }

  function drawDefaultTypebar(ctx, width, height, strike, progress) {
    const travel =
      progress < 0.28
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

  function drawLaserBeam(ctx, width, height, laser, now) {
    const cfg = themeSpec?.mechanicsConfig || {};
    const beamColor = cfg.color || "#00f0ff";
    const coreColor = cfg.core_color || "#ffffff";
    const glow = Math.max(0, Number(cfg.glow) || 14);
    const afterglowMs = Math.max(80, Number(cfg.afterglow_ms) || 220);
    const age = now - laser.start;
    if (age > afterglowMs) return;

    const fade = 1 - age / afterglowMs;
    const beamAlpha = age < 75 ? 1 - age / 75 : 0;
    const emitterX = width * 0.5;
    const emitterY = height + 4;
    const targetX = laser.offsetX;
    const targetY = 18;

    ctx.save();
    ctx.globalCompositeOperation = "lighter";

    if (beamAlpha > 0.02) {
      ctx.shadowColor = beamColor;
      ctx.shadowBlur = glow;
      ctx.strokeStyle = beamColor;
      ctx.globalAlpha = 0.85 * beamAlpha;
      ctx.lineWidth = 3.2;
      ctx.beginPath();
      ctx.moveTo(emitterX, emitterY);
      ctx.lineTo(targetX, targetY);
      ctx.stroke();

      ctx.shadowBlur = glow * 0.4;
      ctx.strokeStyle = coreColor;
      ctx.globalAlpha = beamAlpha;
      ctx.lineWidth = 1.2;
      ctx.beginPath();
      ctx.moveTo(emitterX, emitterY);
      ctx.lineTo(targetX, targetY);
      ctx.stroke();
    }

    // Nachglühen am Einschlagpunkt + 3 kleine Funken
    ctx.shadowColor = beamColor;
    ctx.shadowBlur = glow * fade;
    ctx.fillStyle = coreColor;
    ctx.globalAlpha = 0.9 * fade;
    ctx.beginPath();
    ctx.arc(targetX, targetY, 2.2 + fade * 3.0, 0, Math.PI * 2);
    ctx.fill();

    for (const sp of laser.sparks) {
      const dist = sp.speed * (age / 1000);
      const sx = targetX + Math.cos(sp.angle) * dist;
      const sy = targetY + Math.sin(sp.angle) * dist;
      ctx.fillStyle = beamColor;
      ctx.globalAlpha = 0.72 * fade * fade;
      ctx.beginPath();
      ctx.arc(sx, sy, 1.4, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.restore();
  }

  function drawScene(ctx, width, height, now) {
    clearCanvas(ctx, width, height);
    if (!enabled || reducedEffects) return;

    const mode = getMechanicsMode();
    if (mode === "none") return;

    if (mode === "typebar") {
      drawGearsLayer(ctx, width, height, "behind");
      for (const strike of activeStrikes) {
        const progress = Math.min(1, (now - strike.start) / STRIKE_DURATION_MS);
        if (customRenderers.size === 0) {
          if (!drawSpriteTypebar(ctx, width, height, strike, now)) {
            drawDefaultTypebar(ctx, width, height, strike, progress);
          }
        } else {
          for (const fn of customRenderers.values()) {
            try {
              fn(ctx, strike.event, { width, height, progress, strike });
            } catch {
              // isolated plugin renderer
            }
          }
        }
      }
      drawChassis(ctx, width, height);
      drawGearsLayer(ctx, width, height, "front");
    } else if (mode === "laser") {
      drawGearsLayer(ctx, width, height, "behind");
      drawChassis(ctx, width, height);
      for (const laser of activeLasers) {
        drawLaserBeam(ctx, width, height, laser, now);
      }
      drawGearsLayer(ctx, width, height, "front");
    }
  }

  function drawSingleFrame() {
    if (!canvasEl) return;
    resize();
    const dpr = window.devicePixelRatio || 1;
    const width = canvasEl.width / dpr;
    const height = canvasEl.height / dpr;
    const ctx = canvasEl.getContext("2d");
    ctx.save();
    ctx.scale(dpr, dpr);
    drawScene(ctx, width, height, performance.now());
    ctx.restore();
  }

  function frame(now) {
    if (!canvasEl) {
      rafId = null;
      return;
    }
    const dt = lastFrameTime === null ? 0.016 : Math.min(0.05, Math.max(0.001, (now - lastFrameTime) / 1000));
    lastFrameTime = now;

    // Getriebe-Dynamik mit sanfter Trägheit
    const idleRpm = hasIdleGears()
      ? Math.max(0, ...((themeSpec?.mechanicsConfig?.gears || []).map((g) => Number(g.idle_rpm) || 0)))
      : 0;
    const idleVel = (idleRpm * Math.PI * 2) / 60;
    gearBaseAngle += (gearVelocity + idleVel) * dt;
    gearVelocity *= Math.exp(-3.8 * dt);
    if (Math.abs(gearVelocity) < 0.015) gearVelocity = 0;

    const cfg = themeSpec?.mechanicsConfig || {};
    const strikeLifetime = cfg.typebar_sprite
      ? Math.max(50, (Number(cfg.strike_ms) || 35) + (Number(cfg.return_ms) || 95))
      : STRIKE_DURATION_MS;
    const afterglowMs = Math.max(80, Number(cfg.afterglow_ms) || 220);

    activeStrikes = activeStrikes.filter((s) => now - s.start < strikeLifetime);
    activeLasers = activeLasers.filter((l) => now - l.start < afterglowMs);

    resize();
    const dpr = window.devicePixelRatio || 1;
    const width = canvasEl.width / dpr;
    const height = canvasEl.height / dpr;
    const ctx = canvasEl.getContext("2d");
    ctx.save();
    ctx.scale(dpr, dpr);
    drawScene(ctx, width, height, now);
    ctx.restore();

    const keepRunning =
      enabled &&
      !reducedEffects &&
      (activeStrikes.length > 0 || activeLasers.length > 0 || Math.abs(gearVelocity) > 0.015 || hasIdleGears());

    if (keepRunning) {
      rafId = requestAnimationFrame(frame);
    } else {
      rafId = null;
      lastFrameTime = null;
    }
  }

  function ensureLoop() {
    if (rafId === null && enabled && !reducedEffects) {
      lastFrameTime = null;
      rafId = requestAnimationFrame(frame);
    }
  }

  function triggerRecoil() {
    if (!paperEl || !recoilEnabled || !enabled || reducedEffects) return;
    paperEl.classList.remove("is-recoil");
    void paperEl.offsetWidth;
    paperEl.classList.add("is-recoil");
    if (recoilTimer) clearTimeout(recoilTimer);
    recoilTimer = setTimeout(() => {
      paperEl.classList.remove("is-recoil");
    }, 75);
  }

  function triggerKey({ kind = "char", strikeX } = {}) {
    if (!enabled || reducedEffects) return;
    const mode = getMechanicsMode();
    if (mode === "none") return;

    if (kind === "enter") {
      triggerRecoil();
      gearVelocity -= 4.2; // Kurzer Rücklauf-Schwung
    } else {
      gearVelocity = Math.min(8.5, gearVelocity + 2.3);
    }
    if (!canvasEl) return;

    const width = canvasEl.clientWidth || window.innerWidth;
    const fallbackX = width * (0.36 + Math.random() * 0.28);
    const offsetX =
      typeof strikeX === "number" && Number.isFinite(strikeX)
        ? Math.max(width * 0.14, Math.min(width * 0.86, strikeX))
        : fallbackX;

    if (mode === "laser") {
      activeLasers.push({
        start: performance.now(),
        offsetX,
        sparks: [
          { angle: -Math.PI * 0.25 + (Math.random() - 0.5) * 0.4, speed: 45 + Math.random() * 35 },
          { angle: -Math.PI * 0.75 + (Math.random() - 0.5) * 0.4, speed: 40 + Math.random() * 40 },
          { angle: Math.PI * 0.35 + (Math.random() - 0.5) * 0.5, speed: 30 + Math.random() * 28 },
        ],
      });
      if (activeLasers.length > 6) activeLasers.shift();
    } else {
      activeStrikes.push({
        start: performance.now(),
        offsetX,
        event: { kind, strikeX: offsetX },
      });
      if (activeStrikes.length > 6) activeStrikes.shift();
    }

    ensureLoop();
  }

  function setConfig({ enabled: nextEnabled, recoilEnabled: nextRecoil, reducedEffects: nextReduced } = {}) {
    if (nextEnabled !== undefined) enabled = Boolean(nextEnabled);
    if (nextRecoil !== undefined) recoilEnabled = Boolean(nextRecoil);
    if (nextReduced !== undefined) reducedEffects = Boolean(nextReduced);

    if (!enabled || reducedEffects) {
      activeStrikes = [];
      activeLasers = [];
      gearVelocity = 0;
      if (rafId !== null) {
        cancelAnimationFrame(rafId);
        rafId = null;
        lastFrameTime = null;
      }
      if (canvasEl) {
        const ctx = canvasEl.getContext("2d");
        ctx?.clearRect(0, 0, canvasEl.width, canvasEl.height);
      }
      return;
    }

    drawSingleFrame();
    if (hasIdleGears()) ensureLoop();
  }

  function setThemeMechanics({ themeId, themeBaseUrl, mechanicsConfig } = {}) {
    themeSpec = { themeId, themeBaseUrl, mechanicsConfig };
    activeStrikes = [];
    activeLasers = [];
    gearVelocity = 0;

    // Vorladen von Chassis, Zahnrädern und Sprite-Sheet für ruckelfreien ersten Anschlag
    if (mechanicsConfig?.chassis_image) {
      loadImage(buildThemeAssetUrl(themeBaseUrl, themeId, mechanicsConfig.chassis_image), drawSingleFrame);
    }
    if (Array.isArray(mechanicsConfig?.gears)) {
      for (const g of mechanicsConfig.gears) {
        loadImage(buildThemeAssetUrl(themeBaseUrl, themeId, g.image), drawSingleFrame);
      }
    }
    if (mechanicsConfig?.typebar_sprite) {
      loadImage(buildThemeAssetUrl(themeBaseUrl, themeId, mechanicsConfig.typebar_sprite), drawSingleFrame);
    }

    drawSingleFrame();
    if (hasIdleGears()) ensureLoop();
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

  const redrawAfterResize = () => {
    resize();
    drawSingleFrame();
  };
  window.addEventListener("resize", redrawAfterResize);
  document.addEventListener("fullscreenchange", () => {
    requestAnimationFrame(redrawAfterResize);
  });
  if (canvasEl && typeof ResizeObserver === "function") {
    const ro = new ResizeObserver(redrawAfterResize);
    ro.observe(canvasEl);
  }

  return {
    triggerKey,
    setConfig,
    setThemeMechanics,
    registerRenderer,
    hasActiveLoop: () => rafId !== null,
  };
}
