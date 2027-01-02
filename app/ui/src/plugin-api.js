import { loadWasmModule } from "./wasmLoader.js";

function matchesShortcut(event, shortcut) {
  if (!shortcut) return false;
  const parts = shortcut.split("-").map((p) => p.trim().toLowerCase());
  const key = parts[parts.length - 1];
  const needMod = parts.includes("mod") || parts.includes("ctrl") || parts.includes("cmd");
  const needShift = parts.includes("shift");
  const needAlt = parts.includes("alt");

  const hasMod = event.ctrlKey || event.metaKey;
  if (hasMod !== needMod) return false;
  if (event.shiftKey !== needShift) return false;
  if (event.altKey !== needAlt) return false;
  return event.key.toLowerCase() === key;
}

/**
 * Plugin-Host für Schreibmaschine RS (API v3.0).
 * Lädt aktivierte Vanilla-JS-Plugins als ES-Module mit vollständiger Fehler-Isolation
 * und sauberem Live-Neuladen.
 */
export function createPluginHost({
  createEditorFacade,
  drawers,
  openLektoratTab = null,
  mechanics = null,
  projectApi = null,
  notify,
  configStore,
  listPluginsFn,
  importModuleFn = (url) => import(/* @vite-ignore */ url),
}) {
  const coreCommands = new Map();
  const pluginCommands = new Map();
  const eventListeners = new Map();
  const exportHooks = [];
  const loadedPlugins = new Map(); // id -> { cleanupFns: [] }
  const pluginErrors = new Map(); // id -> string
  let discovered = [];
  let reloadNonce = 0;

  function registerCoreCommand(cmd) {
    coreCommands.set(cmd.id, { ...cmd, source: cmd.source || "Kern" });
  }

  function listAllCommands() {
    return [...coreCommands.values(), ...pluginCommands.values()].sort((a, b) =>
      a.title.localeCompare(b.title, "de"),
    );
  }

  function runCommand(id) {
    const cmd = pluginCommands.get(id) || coreCommands.get(id);
    if (!cmd) return false;
    Promise.resolve(cmd.run()).catch((err) => {
      notify(`Befehl '${cmd.title}' fehlgeschlagen: ${err.message || err}`, true);
    });
    return true;
  }

  function emit(eventName, payload) {
    const set = eventListeners.get(eventName);
    if (!set) return;
    for (const cb of [...set]) {
      try {
        cb(payload);
      } catch (err) {
        notify(`Plugin-Event-Fehler (${eventName}): ${err.message || err}`, true);
      }
    }
  }

  async function runBeforeCompile(job) {
    let current = job;
    for (const hook of exportHooks) {
      try {
        const next = await hook.fn(current);
        if (next) current = next;
      } catch (err) {
        notify(`Export-Hook-Fehler (${hook.pluginId}): ${err.message || err}`, true);
      }
    }
    return current;
  }

  function unloadPlugin(id) {
    const entry = loadedPlugins.get(id);
    if (!entry) return;
    for (const fn of entry.cleanupFns.reverse()) {
      try {
        fn();
      } catch (err) {
        notify(`Plugin-Cleanup-Fehler (${id}): ${err.message || err}`, true);
      }
    }
    loadedPlugins.delete(id);
  }

  function unloadAll() {
    for (const id of [...loadedPlugins.keys()]) {
      unloadPlugin(id);
    }
    pluginErrors.clear();
  }

  async function loadPlugin(meta) {
    const cleanupFns = [];
    const track = (fn) => {
      if (typeof fn === "function") cleanupFns.push(fn);
    };

    const ctx = {
      plugin: {
        id: meta.id,
        name: meta.name,
        version: meta.version,
      },
      commands: {
        register(cmd) {
          if (!cmd || !cmd.id || typeof cmd.run !== "function") {
            throw new Error("Befehl benötigt 'id' und 'run()'.");
          }
          const full = {
            ...cmd,
            source: meta.name,
            pluginId: meta.id,
          };
          pluginCommands.set(cmd.id, full);
          const dispose = () => {
            if (pluginCommands.get(cmd.id) === full) {
              pluginCommands.delete(cmd.id);
            }
          };
          track(dispose);
          return dispose;
        },
      },
      ui: {
        addDrawer(spec) {
          const dispose = drawers.registerDrawer({
            ...spec,
            id: `${meta.id}-${spec.id}`,
          });
          track(dispose);
          return dispose;
        },
        openDrawer(id) {
          drawers.open(`plugin-${meta.id}-${id}`);
        },
        toggleDrawer(id) {
          drawers.toggle(`plugin-${meta.id}-${id}`);
        },
        openLektoratTab(tab) {
          if (typeof openLektoratTab === "function") {
            openLektoratTab(tab);
          } else {
            drawers.open("lektorat");
          }
        },
      },
      editor: createEditorFacade(track),
      wasm: {
        load(fileOrUrl, options = {}) {
          const target =
            typeof fileOrUrl === "string" && !/^(https?:|sm-plugin:)/i.test(fileOrUrl)
              ? { pluginId: meta.id, file: fileOrUrl }
              : fileOrUrl;
          return loadWasmModule(target, options);
        },
      },
      project: {
        getDir: () => projectApi?.getDir?.() || null,
        listDataFiles: () => {
          const dir = projectApi?.getDir?.();
          if (!dir || typeof projectApi?.listDataFiles !== "function") return Promise.resolve([]);
          return projectApi.listDataFiles(dir);
        },
        readCsv: (relPath) => {
          const dir = projectApi?.getDir?.();
          if (!dir || !relPath || typeof projectApi?.readCsv !== "function") return Promise.resolve(null);
          return projectApi.readCsv(dir, relPath);
        },
        listTaxoCards: () => {
          const dir = projectApi?.getDir?.();
          if (!dir || typeof projectApi?.listTaxoCards !== "function") return Promise.resolve([]);
          return projectApi.listTaxoCards(dir);
        },
        readChapters: () => {
          if (typeof projectApi?.readChapters !== "function") return Promise.resolve([]);
          return projectApi.readChapters();
        },
        listAssets: () => {
          if (typeof projectApi?.listAssets !== "function") {
            return Promise.resolve({ images: [], data_files: [], recipes: [], bib_keys: [] });
          }
          return projectApi.listAssets();
        },
        jumpToChapterSpan: (chapterPath, startU16, endU16) => {
          if (typeof projectApi?.jumpToChapterSpan !== "function") return Promise.resolve(false);
          return projectApi.jumpToChapterSpan(chapterPath, startU16, endU16);
        },
        openProjectSearch: (query, replacement = "") => {
          if (typeof projectApi?.openProjectSearch === "function") {
            projectApi.openProjectSearch(query, replacement);
          }
        },
        readApparatus: () => {
          if (typeof projectApi?.readApparatus !== "function") {
            return Promise.resolve({ glossary: [], register_terms: [], eigennamen: [], vocab_words: [] });
          }
          return projectApi.readApparatus();
        },
        saveGlossary: (entries) => {
          if (typeof projectApi?.saveGlossary !== "function") return Promise.resolve();
          return projectApi.saveGlossary(entries);
        },
        saveRegisterTerms: (terms) => {
          if (typeof projectApi?.saveRegisterTerms !== "function") return Promise.resolve();
          return projectApi.saveRegisterTerms(terms);
        },
        fetchSafeHtml: (url) => {
          if (typeof projectApi?.fetchSafeHtml !== "function") {
            return Promise.reject(new Error("SSRF-geschützter HTML-Abruf ist nur in der Desktop-App verfügbar."));
          }
          return projectApi.fetchSafeHtml(url);
        },
      },
      mechanics: {
        registerRenderer(id, fn) {
          if (!mechanics) return () => {};
          const dispose = mechanics.registerRenderer(`${meta.id}:${id}`, fn);
          track(dispose);
          return dispose;
        },
      },
      export: {
        beforeCompile(fn) {
          if (typeof fn !== "function") {
            throw new Error("beforeCompile erwartet eine Funktion.");
          }
          const hook = { pluginId: meta.id, fn };
          exportHooks.push(hook);
          const dispose = () => {
            const idx = exportHooks.indexOf(hook);
            if (idx !== -1) exportHooks.splice(idx, 1);
          };
          track(dispose);
          return dispose;
        },
      },
      config: {
        read: () => configStore.read(meta.id),
        write: (value) => configStore.write(meta.id, value),
      },
      on(eventName, cb) {
        if (!eventListeners.has(eventName)) {
          eventListeners.set(eventName, new Set());
        }
        eventListeners.get(eventName).add(cb);
        const dispose = () => {
          eventListeners.get(eventName)?.delete(cb);
        };
        track(dispose);
        return dispose;
      },
      notify(message, isError = false) {
        notify(message, isError);
      },
    };

    try {
      reloadNonce += 1;
      const sep = meta.entry_url.includes("?") ? "&" : "?";
      const mod = await importModuleFn(`${meta.entry_url}${sep}v=${reloadNonce}`);
      if (!mod || typeof mod.register !== "function") {
        throw new Error("Plugin exportiert keine register(ctx)-Funktion.");
      }
      const userCleanup = await mod.register(ctx);
      if (typeof userCleanup === "function") {
        track(userCleanup);
      }
      loadedPlugins.set(meta.id, { cleanupFns });
      pluginErrors.delete(meta.id);
    } catch (err) {
      // Teilweise registrierte Ressourcen sauber wieder entfernen
      for (const fn of cleanupFns.reverse()) {
        try {
          fn();
        } catch {
          // ignore cleanup failure during failed init
        }
      }
      const msg = err?.message || String(err);
      pluginErrors.set(meta.id, msg);
      notify(`Plugin '${meta.name}' konnte nicht geladen werden: ${msg}`, true);
    }
  }

  async function reloadAll() {
    unloadAll();
    discovered = await listPluginsFn();
    for (const meta of discovered) {
      if (meta.enabled) {
        await loadPlugin(meta);
      }
    }
    return getPluginStates();
  }

  function getPluginStates() {
    return discovered.map((meta) => ({
      ...meta,
      loaded: loadedPlugins.has(meta.id),
      error: pluginErrors.get(meta.id) || null,
    }));
  }

  function attachShortcutListener() {
    document.addEventListener("keydown", (event) => {
      if (event.defaultPrevented) return;
      for (const cmd of pluginCommands.values()) {
        if (cmd.shortcut && matchesShortcut(event, cmd.shortcut)) {
          event.preventDefault();
          Promise.resolve(cmd.run()).catch((err) => {
            notify(`Befehl '${cmd.title}' fehlgeschlagen: ${err.message || err}`, true);
          });
          return;
        }
      }
    });
  }

  return {
    registerCoreCommand,
    listAllCommands,
    runCommand,
    emit,
    runBeforeCompile,
    reloadAll,
    unloadAll,
    getPluginStates,
    attachShortcutListener,
  };
}
