# lib-rust

Rust-Workspace für gemeinsame Komponenten, Styles und Bedienregeln von SmartGuard, VistaPool und ToDo. `mrw-ui` enthält die Browser-Komponenten, `mrw-assets` das CSS und die React-Bindings, `mrw-web` die Startseite, WebSockets, Sitzungen, OpenID Connect und den gemeinsamen SQL-Speicher, `mrw-time` die Kalenderfunktionen und `mrw-tree` die Baumdiagramme.

Die [Architektur](ARCHITECTURE.md) beschreibt die Aufteilung und die Reihenfolge der Extraktion. [Funktionen](FEATURES.md) und [Tests](TESTS.md) dokumentieren den aktuellen Stand.

## Einbinden

Cargo schreibt die Abhängigkeit ins Manifest der Anwendung und hält die aufgelöste Revision in deren `Cargo.lock` fest.

```sh
cargo add -p frontend mrw-ui --git https://github.com/mwaeckerlin/lib-rust.git --tag v0.1.8
cargo add -p server mrw-web --git https://github.com/mwaeckerlin/lib-rust.git --tag v0.1.8
cargo build --locked -p frontend --target wasm32-unknown-unknown
```

Die Befehle verwenden die Paketnamen einer Leptos-App mit Axum-Server. `mrw_web::startup::asset` liefert das gemeinsame CSS unter `ui-kit.css`. `mrw_ui::STYLE` enthält denselben Inhalt.

`mrw-web` bietet die Cargo-Features `oidc` für OpenID Connect, `recording` für den SQL-Speicher und `markdown` für CommonMark-Hilfsfunktionen. Die Startseite, WebSockets und Sitzungen sind ohne diese Features verfügbar.

## Bauen und testen

```sh
rustup target add wasm32-unknown-unknown
cargo build --workspace --all-features --locked
cargo test --workspace --all-features --locked
cargo build --locked -p mrw-ui --features browser-bridge --target wasm32-unknown-unknown
```

GitHub Actions baut und testet den Workspace bei Pushes auf `master` und bei Pull Requests. Der Workflow installiert Rust auf dem Ubuntu-Runner und baut die Browseranbindung für WebAssembly. Cargo bezieht die Crates über den Git-Tag.
