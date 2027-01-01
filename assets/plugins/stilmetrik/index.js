export async function register(ctx) {
  ctx.commands.register({
    id: "stilmetrik.open",
    title: "Stilmetrik & Kapitel-Röntgen öffnen",
    run() {
      if (typeof ctx.ui?.openLektoratTab === "function") {
        ctx.ui.openLektoratTab("style");
        return;
      }
      ctx.notify("Stilmetrik & Kapitel-Röntgen ist im Lektorat unter „Stil & Synonyme“ verfügbar.");
    },
  });
}
