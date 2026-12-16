# Architektur

## Ziel

Eine gemeinsame Implementierung pro UI-Element. Farben, Abstände, Typografie, Interaktion und zugängliches Markup gehören in die Library. Anwendungen liefern Inhalte, Datenquellen und die für ihre Funktionen nötigen Aktionen.

## Zielstruktur des Cargo-Workspace

| Crate | Zuständigkeit |
| --- | --- |
| `mrw-ui` | Leptos-Komponenten für Browser und WebAssembly. Navigation, Profilmenü, Dialoge, Tabellen, Messwertkarten und Diagramme. |
| `mrw-web` | Axum-Bausteine für den nativen Server. Auslieferung des Startdokuments und der Assets, WebSocket-Ereignisse und gemeinsame Sitzungsfunktionen. Jede App gibt ihre Marke und den Einstiegspunkt ihres Browser-Builds an. |
| `mrw-assets` | Plattformunabhängige CSS-Dateien, Design-Tokens und gemeinsame Teile des Startdokuments. Axum und der Browser-Build verwenden dieselben Assets. |

Gemeinsame Nachrichten- und Konfigurationstypen erhalten bei Bedarf ein Crate, das auf Browser und Server kompiliert. Domänenlogik wie Heizungsdatenpunkte, Poolregister und Aufgabenmodelle bleibt in den Anwendungen. Gemeinsame Widgets nehmen semantische Optionen wie Titel, Wert und Aktionen entgegen. Ihre öffentliche API legt die Gestaltung fest.

Version `0.1.0` exportiert die bestehenden Schnittstellen von `ui-kit` und `live-server` über `mrw-ui` und `mrw-web`. Der Workspace verwendet dieselbe Quellrevision wie VistaPool. Das CSS kommt aus `mrw-ui`, die Startseite und ihr Skript aus `mrw-web`. `mrw-assets` gehört zur Zielstruktur der Extraktion.

## Extraktion

1. Die bestehenden SmartGuard-Crates `ui-kit` und `live-server` bilden den Ausgangspunkt. Vor dem Umzug werden Herkunft und Lizenz der Bestandteile geprüft. Die Datumsauswahl erhält eine unabhängige Zeitlogik. Heizkreistypen und deren gespeicherte Konfiguration bleiben bei der App.
2. SmartGuard und VistaPool wechseln gemeinsam auf dieselbe Revision von `lib-rust`. Die CI prüft dafür in beiden Apps den Start, die Navigation und die betroffenen Widgets. Die gemeinsame CSS-Datei stammt aus einem Crate.
3. ToDos Axum-Server verwendet die serverseitigen Crates direkt. Der React/Vite-Build bindet gemeinsame Widgets schrittweise als Web Components mit einem WebAssembly- und JavaScript-Einstieg ein. Die Registrierung von `<task-tree-view>` bietet dafür einen bestehenden Integrationspunkt. Aufgabenmodell, Rollen und Persistenz bleiben bei ToDo.

## Versionierung und Veröffentlichung

Ein Git-Tag bezeichnet eine Workspace-Version. Die CI baut den Workspace nativ, führt seine Tests aus und baut `mrw-ui` für `wasm32-unknown-unknown`. Bei der Umstellung prüfen die Anwendungen die Integration in ihren eigenen Builds. Jede App hält die aufgelöste Revision in ihrem `Cargo.lock` fest und baut mit `--locked`.

Git-Tags sind die erste Bezugsquelle. Sobald die Bibliothek öffentlich nutzbar sein soll, können dafür freigegebene Crates mit `cargo publish -p <crate>` auf crates.io veröffentlicht werden. Crates, von denen andere abhängen, werden zuerst veröffentlicht.
