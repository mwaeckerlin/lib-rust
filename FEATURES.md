# Funktionen

- **F1 Gemeinsame Browser-Oberfläche.** `mrw-ui` stellt die Komponenten und Übersetzungsschlüssel bereit. `mrw-assets` enthält Design-Tokens und die Styles für Komponenten, Formulare und Berichte.
- Kurze Status- und Fehlermeldungen passen ihre Breite dem Inhalt an. Längere Texte brechen bei begrenzter Zeilenlänge um.
- Die Navigation bleibt sichtbar, während der Inhalt scrollt. Links zu Abschnitten scrollen zum Ziel im Inhaltsbereich.
- Anwendungen liefern Daten, Beschriftungen und Aktionen für Anmeldung, Einstellungen, Systemdaten, Messwerte, historische Zustände, Berichte, Downloads und Revisionen. Die Bibliothek rendert die Felder, Gruppen, Tabellen, Dialoge und Statusanzeigen.
- **F2 Gemeinsamer Server-Code.** `mrw-web` stellt Startseite, Startskript, Stylesheet, WebSockets und Sitzungen bereit. Die Geräte-Apps teilen Basisfunktionen für Datenbankkonfiguration, Betriebseinstellungen und das Lesen und Speichern von Messwerten.
- Die Aufzeichnung berechnet Zeitabschnitte und reduziert Datenreihen mit gemeinsamen Funktionen. Sie unterstützt Datenbankschemas mit und ohne gespeicherten Angaben zur zeitlichen Abdeckung.
- Anwendungen teilen das Lesen und Schreiben von Cookies und verwenden dieselbe Frist beim Senden von WebSocket-Nachrichten. Der HTTP-Fehlertyp für SmartGuard und VistaPool liefert Status, Fehlercode, Meldung und strukturierte Parameter.
- **F3 Cargo-Pipeline.** GitHub Actions baut den Workspace nativ, führt seine Tests aus und baut `mrw-ui` für WebAssembly.
- **F4 Kalender.** `mrw-time` bietet Kalenderfunktionen für UTC und Europa/Zurich.
- **F5 Baumdiagramme.** `mrw-tree` verarbeitet hierarchische Daten und erzeugt die interaktive Browseransicht sowie SVG und eigenständiges HTML.
