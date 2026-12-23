= Interaktive Bild- & Tabellen-Karten

Dieses Dokument zeigt alle Prosa-Typst-Bausteine aus Spec 003. Auf der Festplatte steht ausschließlich sauberer Klartext ohne Layout-Code.

== Einzelbild

#bild("bilder/ansicht_a.svg", breite: 55%, ausrichtung: "mitte", text: [Landschaftsstudie (SVG)])

== Bild-Reihe

#bildreihe(
  ("bilder/ansicht_a.svg", [Ansicht A]),
  ("bilder/ansicht_b.svg", [Ansicht B]),
)

== Textumfluss

#umfluss("bilder/ansicht_b.svg", seite: "links", breite: 35%, text: [Fortschritt])[
Der umfließende Fließtext bleibt im Editor jederzeit direkt bearbeitbar. Beim PDF-Export fließt er sauber um die Grafik herum – vollständig offline und ohne externe Typst-Pakete. So verbinden sich ruhige Lesbarkeit im Quellcode und klassischer Buchsatz im exportierten Dokument. Selbst längere Absätze trennen exakt auf Höhe der Unterkante des Bildes und laufen darunter über die volle Satzspiegelbreite weiter.
]

== Externe CSV-Tabelle

#csv-tabelle("daten/statistik.csv", titel: [Projektstatistik], trenner: ";")

== Inline-Tabelle

#table(
  columns: 2,
  [*Eigenschaft*], [*Vorteil*],
  [Plaintext-Dateien], [Überall lesbar und versionierbar],
  [In-Place-Bearbeitung], [Keine Duplikate im Manuskript],
)
