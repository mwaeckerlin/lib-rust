# Tests

| Funktion | Prüfung |
| --- | --- |
| F1 | Der Rustdoc-Test importiert `mrw_ui` und greift auf eine CSS-Variable und einen Übersetzungsschlüssel zu. |
| F2 | Der Rustdoc-Test ruft `mrw_web::startup::asset` auf und prüft die Startseite unter `/pool/`. |
| F3 | Der GitLab-Job `cargo` baut mit dem eingecheckten `Cargo.lock`, führt die Rustdoc-Tests aus und kompiliert `mrw-ui` für `wasm32-unknown-unknown`. |

Die lokalen Cargo-Befehle stehen in der [README](README.md#bauen-und-testen).
