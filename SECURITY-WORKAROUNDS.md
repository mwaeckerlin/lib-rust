# Ersatz für `paste`

SECURITY-WORKAROUND: RUSTSEC-2024-0436, `paste` 1.0.15, geprüft am 2026-12-16, nächste Prüfung am 2027-01-15.

Leptos verwendet `paste` beim Kompilieren. Der Workspace bezieht den [SmartGuard-Ersatz auf Basis von `pastey`](https://github.com/mwaeckerlin/meiertobler-ui/blob/f82a85ac64c9edc1892fe47f55547de885d7636b/SECURITY-WORKAROUNDS.md) aus derselben Git-Revision wie `ui-kit`. Entferne den Patch, sobald die eingesetzte Leptos-Version `paste` nicht mehr benötigt.

Cargo berücksichtigt `[patch.crates-io]` im Stammmanifest. Anwendungen behalten deshalb den entsprechenden Patch in ihrem eigenen Workspace.
