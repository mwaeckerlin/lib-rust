# Tests

| Funktion | Prüfung |
| --- | --- |
| F1 | Die Komponententests prüfen unter anderem Ansichtsprofile, Diagramme und Design-Tokens. Ein Profil behält Anwendungspräferenzen bei einem Dashboard-Reset. In den Anwendungen prüfen Browsertests die Felder und Dialoge für Einstellungen, Steuerung und Revisionen. |
| F2 | Die Startseite und die CSS-Auslieferung werden unter einem Basis-Pfad geprüft. Die ausgelieferte CSS-Datei enthält die gemeinsamen Regeln für die Navigation und Meldungen. Weitere Tests prüfen den WebSocket-Code. |
| F3 | Der GitHub-Actions-Job `cargo` baut mit dem eingecheckten `Cargo.lock`, führt die Tests einschliesslich Rustdoc aus, prüft `mrw-web` ohne optionale Features und kompiliert `mrw-ui` für `wasm32-unknown-unknown`. |
| F4 | Der UTC-Kalender prüft die bisher von ToDo unterstützten Datums- und Zeitformate. |
| F5 | Die übernommenen Renderer-Tests prüfen Formatierung und Mathematik. Die ToDo-Integration vergleicht vollständige SVG- und HTML-Ausgaben mit ihren gespeicherten Referenzen. |

Die lokalen Cargo-Befehle stehen in der [README](README.md#bauen-und-testen).
