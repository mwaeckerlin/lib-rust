# Tests

| Feature | Coverage |
| --- | --- |
| F1 | Component tests cover view profiles, charts and design tokens. A dashboard reset preserves application preferences in the profile. The application browser suites exercise fields and dialogs for settings, device controls and revisions. |
| F1 | `the_browser_header_translates_the_account_controls` covers the four language names and sign-out labels. ToDo browser tests switch languages through the shared header and verify that the language survives reload. |
| F1 | `a_cached_view_defers_changes_until_the_server_view_is_loaded` checks that the current server layout receives the selected display level and the browser sends no earlier preference write. |
| F1 | `mrw-ui/src/period.rs` tests the Zurich days when the clocks change, the return to a rolling period, movement at each date limit and the end date retained when switching from a custom range to a preset. |
| F2 | Tests check the startup page with a WebAssembly entry and CSS delivery under a base path. An embedded panel covers a JavaScript entry, its default language and escaping of translations. The served stylesheet contains the shared rules for navigation and messages. Further tests cover WebSockets. |
| F2 | SmartGuard and VistaPool browser suites exercise session startup and the redirect to Authentik. ToDo's two-tab browser test closes a project WebSocket on network loss and checks that the single replacement resumes at the last observed event. |
| F2 | `active_sessions_exclude_expired_and_revoked_values_without_renewing_the_rest` verifies that background consumers receive only active sessions and leave their last activity intact. |
| F2 | `an_http_error_keeps_its_status_and_structured_details` checks the status and JSON response. `reducing_by_runs_retains_the_observed_gap` and `an_elapsed_hold_can_be_marked_between_observations` check how the recorder reduces measurements and marks gaps. |
| F3 | The GitHub Actions `cargo` job uses the checked-in `Cargo.lock`, runs tests including Rustdoc, checks `mrw-web` without optional features and builds `mrw-ui` for `wasm32-unknown-unknown`. |
| F4 | UTC calendar tests cover the date and time formats supported by ToDo. |
| F5 | Renderer tests cover formatting and geometry. ToDo integration tests compare complete SVG and HTML exports with reference files. |

The [README](README.md#build-and-tests) lists the local Cargo commands.
