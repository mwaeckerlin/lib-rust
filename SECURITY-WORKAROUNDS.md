# Replacement for `paste`

SECURITY-WORKAROUND: RUSTSEC-2024-0436, `paste` 1.0.15, reviewed on 2026-12-16, next review on 2027-01-15.

Leptos uses `paste` during compilation. The workspace uses the [SmartGuard replacement based on `pastey`](https://github.com/mwaeckerlin/meiertobler-ui/blob/f82a85ac64c9edc1892fe47f55547de885d7636b/SECURITY-WORKAROUNDS.md) in [`vendor/paste`](vendor/paste). Remove the patch when the installed version of Leptos no longer needs `paste`.

Cargo reads `[patch.crates-io]` from the root manifest, so each application workspace supplies the corresponding patch.
