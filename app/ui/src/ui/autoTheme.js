/**
 * Automatischer Tag-/Nacht-Theme-Wechsel ohne Polling (0 % Idle-Last).
 * Unterstützt `off`, `system` (`prefers-color-scheme`) und `schedule` (exakter Einzel-Timer).
 */
export function createAutoThemeController({ onSwitchTheme }) {
  let settings = {
    auto_mode: "off",
    day_theme: "papier-hell",
    night_theme: "nacht",
    day_start_hour: 7,
    night_start_hour: 20,
  };

  let mediaQuery = null;
  let scheduleTimer = null;

  function clearTimers() {
    if (scheduleTimer) {
      clearTimeout(scheduleTimer);
      scheduleTimer = null;
    }
    if (mediaQuery) {
      mediaQuery.removeEventListener("change", handleSystemChange);
      mediaQuery = null;
    }
  }

  function isDaytime(now, dayHour, nightHour) {
    const h = now.getHours();
    if (dayHour === nightHour) return true;
    if (dayHour < nightHour) {
      return h >= dayHour && h < nightHour;
    }
    // Über Mitternacht (z. B. Tag 22–6)
    return h >= dayHour || h < nightHour;
  }

  function msUntilNextBoundary(now, dayHour, nightHour) {
    const candidates = [dayHour, nightHour].map((hour) => {
      const target = new Date(now);
      target.setHours(Math.max(0, Math.min(23, Number(hour) || 0)), 0, 0, 0);
      if (target.getTime() <= now.getTime()) {
        target.setDate(target.getDate() + 1);
      }
      return target.getTime() - now.getTime();
    });
    return Math.max(1000, Math.min(...candidates) + 500);
  }

  function handleSystemChange() {
    if (settings.auto_mode === "system") {
      evaluateNow();
    }
  }

  function armScheduleTimer() {
    if (scheduleTimer) clearTimeout(scheduleTimer);
    if (settings.auto_mode !== "schedule") return;
    const delay = msUntilNextBoundary(
      new Date(),
      Number(settings.day_start_hour) || 7,
      Number(settings.night_start_hour) || 20,
    );
    scheduleTimer = setTimeout(() => {
      evaluateNow();
    }, delay);
  }

  function evaluateNow() {
    if (settings.auto_mode === "system") {
      const mq = window.matchMedia?.("(prefers-color-scheme: dark)");
      const target = mq?.matches ? settings.night_theme : settings.day_theme;
      if (target) onSwitchTheme?.(target);
      return;
    }
    if (settings.auto_mode === "schedule") {
      const day = isDaytime(
        new Date(),
        Number(settings.day_start_hour) || 7,
        Number(settings.night_start_hour) || 20,
      );
      const target = day ? settings.day_theme : settings.night_theme;
      if (target) onSwitchTheme?.(target);
      armScheduleTimer();
    }
  }

  function handleVisibilityOrFocus() {
    if (settings.auto_mode === "schedule" && !document.hidden) {
      evaluateNow();
    }
  }

  function configure(nextSettings) {
    clearTimers();
    settings = { ...settings, ...(nextSettings || {}) };
    if (settings.auto_mode === "system" && window.matchMedia) {
      mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
      mediaQuery.addEventListener("change", handleSystemChange);
      evaluateNow();
    } else if (settings.auto_mode === "schedule") {
      evaluateNow();
    }
  }

  document.addEventListener("visibilitychange", handleVisibilityOrFocus);
  window.addEventListener("focus", handleVisibilityOrFocus);

  return {
    configure,
    evaluateNow,
    destroy() {
      clearTimers();
      document.removeEventListener("visibilitychange", handleVisibilityOrFocus);
      window.removeEventListener("focus", handleVisibilityOrFocus);
    },
  };
}
