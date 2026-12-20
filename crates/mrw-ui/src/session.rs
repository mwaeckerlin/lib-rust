//! Browser session state and service addresses.

use leptos::prelude::*;
use std::cell::Cell;
use std::future::Future;

use crate::oidc::BrowserOidc;
use crate::request::Failure;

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

/// Where the application learns how the service authenticates this browser.
pub enum AuthModeSource<T> {
    Configuration,
    Session {
        reported_mode: fn(&T) -> Option<String>,
        local_login_refusal: &'static str,
    },
}

/// Opens the service session or continues sign-in at the identity provider.
pub fn open_session<T, A, S>(
    startup: Option<(RwSignal<bool>, RwSignal<Option<Failure>>)>,
    source: AuthModeSource<T>,
    browser: BrowserOidc,
    read_auth: impl Fn(&'static str) -> A + 'static,
    read_session: impl FnOnce(&'static str) -> S + 'static,
    on_open: impl FnOnce(T) + 'static,
) where
    T: 'static,
    A: Future<Output = Result<AuthMode, Failure>> + 'static,
    S: Future<Output = Result<T, Failure>> + 'static,
{
    leptos::task::spawn_local(async move {
        let open = async {
            let install_mode = |mode: String| {
                let uses_oidc = mode == "oidc";
                set_auth_mode(mode);
                uses_oidc
            };
            let configured_oidc = if matches!(&source, AuthModeSource::Configuration) {
                if auth_mode().is_none() { set_auth_mode(read_auth("/api/auth").await?.mode); }
                Some(oidc())
            } else {
                None
            };
            let landing = browser.landing();
            match read_session("/api/session").await {
                Ok(info) => {
                    let uses_oidc = match source {
                        AuthModeSource::Configuration => configured_oidc == Some(true),
                        AuthModeSource::Session { reported_mode, .. } => {
                            let mode = match reported_mode(&info) {
                                Some(mode) => Some(mode),
                                None => read_auth("/api/auth").await.ok().map(|auth| auth.mode),
                            };
                            mode.is_some_and(install_mode)
                        }
                    };
                    if uses_oidc && browser.signed_in(landing.completed) { return Ok(true); }
                    set_login_reason(None);
                    on_open(info);
                }
                Err(failure) => {
                    let local_refusal = matches!((&source, &failure),
                        (AuthModeSource::Session { local_login_refusal, .. }, Failure::Api { status: 401, body })
                            if body.code == *local_login_refusal);
                    if configured_oidc == Some(false) || !(local_refusal || failure.session_ended()) {
                        return Err(failure);
                    }
                    let uses_oidc = match configured_oidc {
                        Some(uses_oidc) => uses_oidc,
                        None => install_mode(read_auth("/api/auth").await?.mode),
                    };
                    if uses_oidc {
                        if local_refusal { return Err(failure); }
                        return Ok(browser.continue_sign_in(landing));
                    }
                    let code = failure.code();
                    set_login_reason((code != "no_session").then_some(code));
                }
            }
            Ok(false)
        }.await;
        match open {
            Ok(true) => return,
            Ok(false) => (),
            Err(failure) => {
                if let Some((_, error)) = startup { error.set(Some(failure)); }
                else { set_login_reason(Some(failure.code())); }
            }
        }
        if let Some((checked, _)) = startup { checked.set(true); }
    });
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
