//! Browser session state and service addresses.

use leptos::prelude::*;
use std::cell::Cell;

thread_local! {
    static BASE: String = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.base_uri().ok().flatten())
        .and_then(|uri| web_sys::Url::new(&uri).ok())
        .map(|url| url.pathname())
        .filter(|path| path.starts_with('/') && path.ends_with('/'))
        .unwrap_or_else(|| "/".into());
    static MODE: ArcRwSignal<Option<String>> = ArcRwSignal::new(None);
    static LOGIN_REASON: ArcRwSignal<Option<String>> = ArcRwSignal::new(None);
}

pub fn base() -> String {
    BASE.with(String::clone)
}

pub fn url(path: &str) -> String {
    format!("{}{}", base(), path.trim_start_matches('/'))
}

pub fn auth_mode() -> Option<String> {
    MODE.with(|mode| mode.get())
}

pub fn oidc() -> bool {
    auth_mode().as_deref() == Some("oidc")
}

pub fn set_auth_mode(mode: String) {
    MODE.with(|current| current.set(Some(mode)));
}

pub fn login_reason() -> Option<String> {
    LOGIN_REASON.with(|reason| reason.get())
}

pub fn set_login_reason(code: Option<String>) {
    LOGIN_REASON.with(|reason| reason.set(code));
}

#[derive(serde::Deserialize)]
pub struct AuthMode {
    pub mode: String,
}

/// Tracks which session owns outstanding requests while the application prepares its data.
pub struct Session<T: 'static> {
    current: ArcRwSignal<Option<T>>,
    generation: Cell<u64>,
}

impl<T: Clone + PartialEq + Send + Sync + 'static> Default for Session<T> {
    fn default() -> Self {
        Self { current: ArcRwSignal::new(None), generation: Cell::new(0) }
    }
}

impl<T: Clone + PartialEq + Send + Sync + 'static> Session<T> {
    pub fn get(&self) -> Option<T> {
        self.current.get()
    }

    pub fn generation(&self) -> u64 {
        self.generation.get()
    }

    pub fn with_untracked<U>(&self, read: impl FnOnce(&Option<T>) -> U) -> U {
        self.current.with_untracked(read)
    }

    pub fn changed(&self, info: &Option<T>) -> bool {
        self.current.with_untracked(|current| current != info)
    }

    pub fn advance(&self) {
        self.generation.set(self.generation.get() + 1);
    }

    pub fn publish(&self, info: Option<T>) {
        self.current.set(info);
    }
}

/// Starts the signed-in tasks once for each session and stops them on sign-out.
pub fn watch_session(signed_in: fn() -> bool, generation: fn() -> u64, start: fn(), stop: fn()) {
    Effect::new(move |previous: Option<u64>| {
        let signed_in = signed_in();
        let current = generation();
        if previous != Some(current) {
            if signed_in { start(); } else { stop(); }
        }
        current
    });
}
