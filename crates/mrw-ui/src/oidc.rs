//! Preserve the browser's destination through a server-managed OpenID Connect flow.

use web_sys::{Storage, Url, Window};

thread_local! {
    static LOGOUT_PENDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// While the application ends its session, a poll may already see the session is gone. The
/// pending logout owns the subsequent navigation.
pub fn logout_pending() -> bool {
    LOGOUT_PENDING.with(std::cell::Cell::get)
}

pub struct PendingLogout(());

impl PendingLogout {
    pub fn begin() -> Option<Self> {
        (!LOGOUT_PENDING.with(|pending| pending.replace(true))).then(|| Self(()))
    }
}

impl Drop for PendingLogout {
    fn drop(&mut self) {
        LOGOUT_PENDING.with(|pending| pending.set(false));
    }
}

#[derive(Default)]
pub struct Landing {
    pub completed: bool,
    pub failure: Option<String>,
}

pub struct BrowserOidc {
    namespace: &'static str,
    base: String,
    login_url: String,
}

/// Determines which failed sign-outs leave the current session open.
pub enum LogoutFailure {
    Report,
    ReportWithIdentityProvider,
}

pub fn logout_action<F>(
    policy: LogoutFailure,
    generation: fn() -> u64,
    is_current: fn(u64) -> bool,
    request: fn() -> F,
    clear_session: fn(),
    browser: fn() -> BrowserOidc,
) -> (leptos::prelude::Callback<()>, leptos::prelude::RwSignal<Option<crate::request::Failure>>)
where
    F: std::future::Future<Output = Result<(), crate::request::Failure>> + 'static,
{
    use crate::session::{oidc, set_login_reason};
    use leptos::prelude::*;

    let failure = RwSignal::new(None);
    let action = Callback::new(move |()| {
        let Some(pending) = PendingLogout::begin() else { return };
        let identity_provider = oidc();
        let generation = generation();
        let report_failure = matches!(policy, LogoutFailure::Report) || identity_provider;
        let read_mode_again = matches!(policy, LogoutFailure::Report);
        failure.set(None);
        leptos::task::spawn_local(async move {
            let _pending = pending;
            let result = request().await;
            if !is_current(generation) {
                return;
            }
            if let Err(error) = result && report_failure && !error.session_ended() {
                let _ = failure.try_set(Some(error));
                return;
            }
            set_login_reason(None);
            clear_session();
            let sign_in = if read_mode_again { oidc() } else { identity_provider };
            if sign_in && !browser().after_logout() {
                set_login_reason(Some("oidc_session".into()));
            }
        });
    });
    (action, failure)
}

impl BrowserOidc {
    pub fn for_app(namespace: &'static str) -> Self {
        Self::new(namespace, crate::session::base(), crate::session::url("auth/login"))
    }

    pub fn new(namespace: &'static str, base: String, login_url: String) -> Self {
        Self { namespace, base, login_url }
    }

    fn key(&self) -> String {
        format!("{}.oidc.destination:{}", self.namespace, self.base)
    }

    fn target(&self, window: &Window, address: &str) -> Option<Url> {
        let parsed = Url::new(address).ok()?;
        let origin = window.location().origin().ok()?;
        (parsed.origin() == origin && parsed.username().is_empty() && parsed.password().is_empty()
            && parsed.pathname().starts_with(&self.base)).then_some(parsed)
    }

    pub fn landing(&self) -> Landing {
        let location = web_sys::window().map(|window| window.location());
        let search = location.filter(|location| location.pathname().ok().as_deref() == Some(self.base.as_str()))
            .and_then(|location| location.search().ok()).unwrap_or_default();
        let parameters = search.trim_start_matches('?').split('&');
        let completed = parameters.clone().any(|parameter| parameter == "oidc_complete=1");
        let failure = parameters.filter_map(|parameter| parameter.strip_prefix("login_error="))
            .find(|code| !code.is_empty() && code.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'))
            .map(str::to_owned);
        Landing { completed, failure }
    }

    fn remember_destination(&self, window: &Window) {
        let landing = self.landing();
        if landing.completed || landing.failure.is_some() { return; }
        if let (Some(storage), Some(address)) = (tab(window), window.location().href().ok().and_then(|href| self.target(window, &href))) {
            let _ = storage.set_item(&self.key(), &address.href());
        }
    }

    pub fn start(&self) -> bool {
        let Some(window) = web_sys::window() else { return false };
        self.remember_destination(&window);
        window.location().replace(&self.login_url).is_ok()
    }

    /// Retries a failed OpenID Connect sign-in, or asks the application to read the auth mode again.
    pub fn retry(&self, read_auth_mode: Option<fn()>) {
        crate::session::set_login_reason(None);
        if let Some(read) = read_auth_mode.filter(|_| crate::session::auth_mode().is_none()) {
            read();
        } else if !self.start() {
            crate::session::set_login_reason(Some("oidc_session".into()));
        }
    }

    /// Returns true while the browser redirects to the identity provider.
    pub fn continue_sign_in(&self, landing: Landing) -> bool {
        if let Some(error) = landing.failure {
            crate::session::set_login_reason(Some(error));
        } else if landing.completed || !self.start() {
            crate::session::set_login_reason(Some("oidc_session".into()));
        } else {
            return true;
        }
        false
    }

    /// Start sign-in at the home page after the application has ended its own session.
    pub fn after_logout(&self) -> bool {
        self.clear_destination();
        web_sys::window().is_some_and(|window| window.location().replace(&self.login_url).is_ok())
    }

    fn clear_destination(&self) {
        if let Some(storage) = web_sys::window().as_ref().and_then(tab) {
            let _ = storage.remove_item(&self.key());
        }
    }

    /// Call only after the service confirms a session. Returns true while the browser is
    /// loading the remembered destination.
    pub fn signed_in(&self, completed: bool) -> bool {
        let Some(window) = web_sys::window() else { return false };
        let address = tab(&window).and_then(|storage| storage.get_item(&self.key()).ok().flatten());
        self.clear_destination();
        if !completed { return false; }
        if let Some(target) = address.and_then(|address| self.target(&window, &address))
            && (target.pathname() != self.base || !target.search().is_empty() || !target.hash().is_empty())
            && window.location().replace(&target.href()).is_ok() {
            return true;
        }
        if let Ok(history) = window.history() {
            let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&self.base));
        }
        false
    }
}

fn tab(window: &Window) -> Option<Storage> {
    window.session_storage().ok().flatten()
}
