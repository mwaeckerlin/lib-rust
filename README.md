# lib-rust

Rust-Workspace für gemeinsame Komponenten, Styles und Bedienregeln von SmartGuard, VistaPool und ToDo. Dieses Repository startet mit dem Entwurf für die Extraktion.

Die [Architektur](ARCHITECTURE.md) beschreibt die Aufteilung und die Reihenfolge der Extraktion.

## Cargo

Sobald die ersten Crates im Workspace liegen, bindet eine App sie über einen freigegebenen Git-Tag ein. Cargo schreibt die Abhängigkeit ins Manifest und hält die aufgelöste Revision in `Cargo.lock` fest. Die Anwendung behält ihren eigenen Build und Release.

```sh
cargo add -p frontend mrw-ui --git ssh://git@gitlab.com/mwaeckerlin/lib-rust.git --tag v0.1.0
cargo build --locked -p frontend --target wasm32-unknown-unknown
```

Das Beispiel gilt für den Workspace einer Leptos-App. Der Tag bezeichnet den geplanten ersten Library-Release.
