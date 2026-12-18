# Architecture

## Goal

Each interface element has one implementation. The library defines its colours, spacing, typography, interaction and accessible markup. Applications supply content, data sources and actions.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `mrw-ui` | Leptos components for browsers and WebAssembly, including navigation, account menus, dialogs, tables, reading cards and charts. |
| `mrw-web` | Axum building blocks for the native server, including the startup page, assets, WebSocket events and sessions. Each app supplies its brand and browser entry point. |
| `mrw-assets` | Shared CSS, design tokens and React bindings. The Axum server and the browser build use the same assets. |
| `mrw-time` | Gregorian calendar dates and time functions for UTC and Europe/Zurich. |
| `mrw-tree` | Interactive tree diagrams, SVG and standalone HTML exports. The browser and server use the same renderer assets. |

Shared message and configuration types can live in crates that compile for the browser and server. Applications own domain logic such as heating datapoints, pool registers and task models. Shared widgets accept options such as titles, values and actions through their public API.

The workspace implements the interfaces originally exported from SmartGuard's `ui-kit` and `live-server` crates. `mrw-web` serves the stylesheet from `mrw-assets` as `ui-kit.css` alongside the startup page and script. The Lucide licence notices are in `mrw-ui`.

Widgets accept data and variants such as a card accent colour, an optional illustration or column priority in a report table. The library controls how they render. Additional application data in view profiles keeps its JSON keys and survives a dashboard reset.

JavaScript applications use the `mrw-ui` header through WebAssembly. `mrw-assets` supplies React bindings for sidebars, forms, status boards, hierarchical lists, editors, history, settings and scheduling. The browser build finds these assets in the revision resolved by Cargo. The tree renderer keeps its HTML template, fonts and browser implementation.

## Integration

Axum servers import the native crates directly. Leptos applications use the shared browser components. React and Vite builds can import the same header through WebAssembly and use the shared React bindings for other widgets. The shared layout puts main views and the account menu in the header and can put contextual controls in a sidebar. Each application supplies its domain data and keeps ownership of its configuration and persistence. Application CI checks startup, navigation and the widgets the application uses.

## Licence and releases

The library's own code uses the MIT licence. Lucide and the vendored `paste` implementation carry their own licence notices.

A Git tag identifies each workspace release. CI builds and tests the native workspace and builds `mrw-ui` for `wasm32-unknown-unknown`. Each application checks the integration in its own build, records the resolved revision in `Cargo.lock` and builds with `--locked`.

Applications install releases from Git tags. A release to crates.io would use `cargo publish -p <crate>` for each crate, with dependency crates published first.
