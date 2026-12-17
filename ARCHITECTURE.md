# Architektur

## Ziel

Eine gemeinsame Implementierung pro UI-Element. Farben, Abstände, Typografie, Interaktion und zugängliches Markup gehören in die Library. Anwendungen liefern Inhalte, Datenquellen und die für ihre Funktionen nötigen Aktionen.

## Zielstruktur des Cargo-Workspace

| Crate | Zuständigkeit |
| --- | --- |
| `mrw-ui` | Leptos-Komponenten für Browser und WebAssembly. Navigation, Profilmenü, Dialoge, Tabellen, Messwertkarten und Diagramme. |
| `mrw-web` | Axum-Bausteine für den nativen Server. Auslieferung des Startdokuments und der Assets, WebSocket-Ereignisse und gemeinsame Sitzungsfunktionen. Jede App gibt ihre Marke und den Einstiegspunkt ihres Browser-Builds an. |
| `mrw-assets` | Plattformunabhängige CSS-Dateien, Design-Tokens und React-Bindings. Axum und der Browser-Build verwenden dieselben Assets. |
| `mrw-time` | Gregorianische Kalenderdaten sowie Zeitfunktionen für UTC und Europa/Zurich. |
| `mrw-tree` | Interaktive Baumdiagramme, SVG und eigenständige HTML-Exporte. Browser und Server greifen auf dieselben Renderer-Artefakte zu. |

Gemeinsame Nachrichten- und Konfigurationstypen erhalten bei Bedarf ein Crate, das auf Browser und Server kompiliert. Domänenlogik wie Heizungsdatenpunkte, Poolregister und Aufgabenmodelle bleibt in den Anwendungen. Gemeinsame Widgets nehmen semantische Optionen wie Titel, Wert und Aktionen entgegen. Ihre öffentliche API legt die Gestaltung fest.

Version `0.1.0` exportiert die Schnittstellen von `ui-kit` und `live-server` aus SmartGuard. Seit der Extraktion enthält der Workspace deren Implementierung selbst. `mrw-web` liefert das CSS von `mrw-assets` unter `ui-kit.css` mit der Startseite und dem Startskript aus. Die Lucide-Lizenzhinweise liegen in `mrw-ui`.

Widgets nehmen Daten und Varianten entgegen. Eine Anwendung kann beispielsweise die Akzentfarbe einer Karte, eine optionale Illustration oder die Priorität von Spalten einer Berichtstabelle angeben. Die Bibliothek legt die Darstellung fest. Zusätzliche Anwendungsdaten in Ansichtsprofilen behalten ihre bestehenden JSON-Schlüssel und überstehen den Reset des Dashboards.

Der JavaScript-Build verwendet den Header aus `mrw-ui` über WebAssembly. `mrw-assets` liefert React-Bindings für die Seitenleiste, Formulare, Status-Boards, hierarchische Listen, Editoren, Verlauf, Einstellungen und Planung. Der Build ermittelt die Dateien über die von Cargo aufgelöste Bibliotheksrevision. Baumdiagramme behalten ihre bisherige HTML-Vorlage, ihre Schriften und ihre Browser-Implementierung.

## Extraktion

1. Die bestehenden SmartGuard-Crates `ui-kit` und `live-server` bilden den Ausgangspunkt. Vor dem Umzug werden Herkunft und Lizenz der Bestandteile geprüft. Die Datumsauswahl erhält eine unabhängige Zeitlogik. Heizkreistypen und deren gespeicherte Konfiguration bleiben bei der App.
2. SmartGuard und VistaPool wechseln gemeinsam auf dieselbe Revision von `lib-rust`. Die CI prüft dafür in beiden Apps den Start, die Navigation und die betroffenen Widgets. Die gemeinsame CSS-Datei stammt aus einem Crate.
3. ToDos Axum-Server verwendet die serverseitigen Crates direkt. Der React/Vite-Build bindet gemeinsame Widgets über einen WebAssembly- und JavaScript-Einstieg ein. Der gemeinsame Header enthält die Hauptansichten und das Profilmenü. Projektwahl, Projektaktionen und Filter stehen in der Seitenleiste. Aufgabenmodell, Rollen und Persistenz verwaltet ToDo.

## Lizenz und Veröffentlichung

Der eigene Code von `lib-rust` steht unter MIT. Die übernommenen Lizenzhinweise für Lucide und die vendorte `paste`-Implementierung gelten für deren Bestandteile.

Ein Git-Tag bezeichnet eine Workspace-Version. Die CI baut den Workspace nativ, führt seine Tests aus und baut `mrw-ui` für `wasm32-unknown-unknown`. Bei der Umstellung prüfen die Anwendungen die Integration in ihren eigenen Builds. Jede App hält die aufgelöste Revision in ihrem `Cargo.lock` fest und baut mit `--locked`.

Git-Tags sind die erste Bezugsquelle. Sobald die Bibliothek öffentlich nutzbar sein soll, können dafür freigegebene Crates mit `cargo publish -p <crate>` auf crates.io veröffentlicht werden. Crates, von denen andere abhängen, werden zuerst veröffentlicht.
