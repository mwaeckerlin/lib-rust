# lib-rust

Shared crates for all Rust projects in the `mwaeckerlin` GitHub namespace. `mrw-ui` provides browser components, `mrw-assets` provides CSS and React bindings, and `mrw-web` provides the startup page, WebSockets, sessions, OpenID Connect and shared SQL storage. `mrw-time` provides calendar functions and `mrw-tree` renders tree diagrams.

The [architecture](ARCHITECTURE.md) describes the crates and how the applications integrate them. [Features](FEATURES.md) and [tests](TESTS.md) describe the available functionality and its coverage.

## Installation

Cargo adds the dependency to the application manifest and records the resolved revision in its `Cargo.lock`.

```sh
cargo add -p frontend mrw-ui --git https://github.com/mwaeckerlin/lib-rust.git --tag v0.1.10
cargo add -p server mrw-web --git https://github.com/mwaeckerlin/lib-rust.git --tag v0.1.10
cargo build --locked -p frontend --target wasm32-unknown-unknown
```

The commands use the package names of a Leptos application with an Axum server. `mrw_web::startup::asset` serves the shared CSS as `ui-kit.css`. `mrw_ui::STYLE` contains the same stylesheet.

The shared startup page embeds its loader and uses `mrw_web::response::live_content_security_policy` to allow that script by its hash. A server that supplies its own HTML can render `mrw_web::startup::Panel` in the page body and serve `mrw_web::startup::SCRIPT` as a module. The loader opens the configured entry and shows a retry on failure. A mounted application dispatches `mrw-startup-ready` when its interface is ready.

`mrw_ui::session::open_session` checks the application session and continues OpenID Connect when the session ends. `mrw_ui::period::history_period_control` manages selection and date navigation for recorders. The selection can be limited to recorded dates or allow a custom range beyond them. `mrw-assets` provides `connectWebSocket` for JavaScript applications. It connects, retries and closes the socket while the application handles its own messages.

`mrw-web` offers the Cargo features `oidc` for OpenID Connect, `recording` for SQL storage and `markdown` for CommonMark helpers. The startup page, WebSockets and sessions are available without optional features.

## Build and tests

```sh
rustup target add wasm32-unknown-unknown
cargo build --workspace --all-features --locked
cargo test --workspace --all-features --locked
cargo build --locked -p mrw-ui --features browser-bridge --target wasm32-unknown-unknown
```

GitHub Actions builds and tests the workspace on pushes to `master` and on pull requests. The workflow installs Rust on an Ubuntu runner and builds the browser bindings for WebAssembly. Cargo resolves the crates from the Git tag selected by each application.
