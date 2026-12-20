# Features

- **F1 Shared interface.** `mrw-ui` supplies browser components and message keys. `mrw-assets` supplies design tokens and styles for components, forms and reports.
- Short status and error messages fit their content. Longer messages wrap at a limited line length.
- JavaScript applications can use the same account-menu language chooser as Leptos applications. Shared React components accept an application dictionary.
- Navigation stays visible as content scrolls. Section links scroll to their target within the content area.
- Applications supply data, labels and actions for sign-in, settings, system information, readings, historical states, reports, downloads and revisions. The library renders fields, groups, tables, dialogs and status indicators.
- Applications can render a cached view while fetching the current layout. Layout controls become available once the current view arrives. The display level remains selectable and is saved with the current layout.
- Dashboard period controls share the same selection and date navigation. The application supplies its valid date range and loads the data for the selection.
- Browser WebSocket connections share reconnection and cleanup. The application supplies its event handling and decides which close codes end the session.
- **F2 Shared server code.** `mrw-web` supplies the startup page and embeddable panel, the script for JavaScript and WebAssembly entries, stylesheet, WebSockets and sessions. The device applications share database configuration, runtime settings and functions that read and store measurements.
- The startup panel offers a retry after a load fails. Background workers can inspect active sessions without extending their lifetime.
- The recorder groups measurements by period and reduces time series using shared functions. It supports database schemas with and without stored coverage information.
- Applications share cookie handling and the WebSocket send deadline. SmartGuard and VistaPool use an HTTP error type that carries the status, error code, message and structured parameters.
- **F3 Cargo workflow.** GitHub Actions builds and tests the native workspace and builds `mrw-ui` for WebAssembly.
- **F4 Calendar.** `mrw-time` provides calendar functions for UTC and Europe/Zurich.
- **F5 Tree diagrams.** `mrw-tree` renders hierarchical data as an interactive browser view, SVG or standalone HTML.
