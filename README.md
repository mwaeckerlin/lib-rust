# lib-rust

Rust-Workspace für gemeinsame Komponenten, Styles und Bedienregeln von SmartGuard, VistaPool und ToDo. Version `0.1.0` stellt die vorhandenen SmartGuard-Bibliotheken unter den Crate-Namen `mrw-ui` und `mrw-web` bereit. Beide beziehen ihre Implementierung aus derselben SmartGuard-Revision.

Die [Architektur](ARCHITECTURE.md) beschreibt die Aufteilung und die Reihenfolge der Extraktion. [Funktionen](FEATURES.md) und [Tests](TESTS.md) dokumentieren den aktuellen Stand.

## Einbinden

Cargo schreibt die Abhängigkeit ins Manifest der Anwendung und hält die aufgelöste Revision in deren `Cargo.lock` fest. Bei einem privaten GitLab-Projekt benötigt auch der Runner der Anwendung Leserechte auf das Repository.

```sh
cargo add -p frontend mrw-ui --git ssh://git@gitlab.com/mwaeckerlin/lib-rust.git --tag v0.1.0
cargo add -p server mrw-web --git ssh://git@gitlab.com/mwaeckerlin/lib-rust.git --tag v0.1.0
cargo build --locked -p frontend --target wasm32-unknown-unknown
```

Die Befehle verwenden die Paketnamen einer Leptos-App mit Axum-Server. `mrw_ui::STYLE` liefert das gemeinsame CSS. `mrw_web::startup::asset` liefert die Startseite und das Startskript.

## Bauen und testen

```sh
rustup target add wasm32-unknown-unknown
cargo build --workspace --locked
cargo test --workspace --locked
cargo build --locked -p mrw-ui --target wasm32-unknown-unknown
```

GitLab führt den nativen Build, die Cargo-Tests und den WebAssembly-Build bei Pushes und Merge Requests aus. Der GitLab-Runner verwendet das Rust-Image als Arbeitsumgebung. Der Git-Tag stellt die Crates für Cargo bereit.
