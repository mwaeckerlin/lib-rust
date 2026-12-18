//! Shared page frames and messages.

use crate::{board::{CardTitle, CardTitleLevel}, header::LanguageChoice, text::{abbreviated, t, tf}};
use leptos::attr::any_attribute::AnyAttribute;
use leptos::prelude::*;

#[component]
pub fn SystemFrame(children: Children) -> impl IntoView {
    view! { <section class="system"><h1>{move || t("system.title")}</h1>{children()}</section> }
}

#[component]
pub fn SystemFacts(children: Children) -> impl IntoView {
    view! { <div class="system-facts">{children()}</div> }
}

#[component]
pub fn SystemDocument(
    title: Signal<String>,
    #[prop(optional)] document: Option<&'static str>,
    #[prop(optional)] source: Option<String>,
    children: Children,
) -> impl IntoView {
    let level = if source.is_some() { CardTitleLevel::Subsection } else { CardTitleLevel::Section };
    view! {
        <section class="document" data-document=document data-source=source>
            <CardTitle level=level>{move || title.get()}</CardTitle>
            {children()}
        </section>
    }
}

#[component]
pub fn SystemRecorder(children: Children) -> impl IntoView {
    view! {
        <section class="document recorder" data-document="recorder">
            <CardTitle level=CardTitleLevel::Section>{move || t("system.recorder")}</CardTitle>
            {children()}
        </section>
    }
}

#[component]
pub fn RecorderDetails(
    state: &'static str,
    summary: String,
    interval_seconds: f64,
    times: Vec<(&'static str, &'static str, Option<f64>)>,
    #[prop(optional)] login: Option<String>,
) -> impl IntoView {
    recorder_details(state, summary, interval_seconds, times, login)
}

fn recorder_details(
    state: &'static str,
    summary: String,
    interval_seconds: f64,
    times: Vec<(&'static str, &'static str, Option<f64>)>,
    login: Option<String>,
) -> impl IntoView {
    let times = times.into_iter().map(|(name, field, at)| view! {
        <dt>{t(name)}</dt>
        <dd data-field=field>{at.map(|time| crate::format::date_time(time).replace('\u{a0}', " "))
            .unwrap_or_else(|| t("system.recorder_never"))}</dd>
    }).collect_view();
    view! {
        <dl data-recorder="active">
            <dt>{t("system.recorder_state")}</dt><dd class="dot" data-state=state data-login=login>{summary}</dd>
            <dt>{t("system.recorder_interval")}</dt>
            <dd>{tf("system.recorder_seconds", &[("seconds", crate::format::number(interval_seconds, 0))])}</dd>
            {times}
        </dl>
    }
}

#[derive(Clone)]
pub enum RecorderReading {
    Inactive,
    Active {
        state: &'static str,
        summary: String,
        interval_seconds: f64,
        times: Vec<(&'static str, &'static str, Option<f64>)>,
        login: Option<String>,
    },
}

#[component]
pub fn RecorderPanel<E>(
    reading: Signal<Option<Result<RecorderReading, E>>>,
    show_error: Callback<E, AnyView>,
    #[prop(optional)] extra: ViewFn,
) -> impl IntoView
where
    E: Clone + Send + Sync + 'static,
{
    view! {
        <SystemRecorder>
            {move || match reading.get() {
                None => view! { <LoadingMessage text=Signal::derive(|| t("value.loading")) /> }.into_any(),
                Some(Err(error)) => show_error.run(error),
                Some(Ok(RecorderReading::Inactive)) => {
                    view! { <p class="message info" data-recorder="inactive">{t("system.recorder_inactive")}</p> }.into_any()
                }
                Some(Ok(RecorderReading::Active { state, summary, interval_seconds, times, login })) => {
                    recorder_details(state, summary, interval_seconds, times, login).into_any()
                }
            }}
            {extra.run()}
        </SystemRecorder>
    }
}

#[component]
pub fn ProblemsPage(children: Children) -> impl IntoView {
    view! {
        <section class="errors-page">
            <h1>{move || crate::text::t("nav.errors")}</h1>
            {children()}
        </section>
    }
}

#[component]
pub fn EmptyErrors() -> impl IntoView {
    view! { <p data-errors="empty" role="status">{move || crate::text::t("errors.empty")}</p> }
}

#[component]
pub fn LoginFrame(
    title: Signal<String>,
    reason: Signal<Option<(String, String)>>,
    children: Children,
) -> impl IntoView {
    view! {
        <main class="login" id="main">
            <div class="login-heading">
                <h1>{move || title.get()}</h1>
                <LanguageChoice name="language-login" compact=true />
            </div>
            {move || reason.get().map(|(code, text)| view! {
                <p class="message warning" role="alert" data-reason=code>{text}</p>
            })}
            {children()}
        </main>
    }
}

#[component]
pub fn CredentialsForm(
    user_label: Signal<String>,
    password_label: Signal<String>,
    submit_label: Signal<String>,
    user: RwSignal<String>,
    password: RwSignal<String>,
    busy: Signal<bool>,
    on_submit: Callback<()>,
) -> impl IntoView {
    view! {
        <form on:submit=move |event: leptos::ev::SubmitEvent| {
            event.prevent_default();
            on_submit.run(());
        }>
            <label>
                <span>{move || user_label.get()}</span>
                <input name="username" autocomplete="username" required
                    prop:value=move || user.get() on:input=move |event| user.set(event_target_value(&event)) />
            </label>
            <label>
                <span>{move || password_label.get()}</span>
                <input name="password" type="password" autocomplete="current-password" required
                    prop:value=move || password.get() on:input=move |event| password.set(event_target_value(&event)) />
            </label>
            <button type="submit" class="primary" disabled=move || busy.get()>{move || submit_label.get()}</button>
        </form>
    }
}

#[component]
pub fn LoginPrompt(text: Signal<String>, action: Signal<String>, on_open: Callback<()>) -> impl IntoView {
    view! {
        <p>{move || text.get()}</p>
        <p><button type="button" class="primary" on:click=move |_| on_open.run(())>{move || action.get()}</button></p>
    }
}

#[component]
pub fn LoginIntroduction(children: Children) -> impl IntoView {
    view! { <div class="login-intro">{children()}</div> }
}

#[component]
pub fn OidcStatus(
    #[prop(default = Signal::derive(|| t("app.starting")))] pending: Signal<String>,
    reason: Signal<Option<(String, String)>>,
    on_retry: Callback<()>,
) -> impl IntoView {
    view! {
        <main id="main" class="oidc-status">
            {move || match reason.get() {
                Some((code, text)) => view! {
                    <p class="message warning" role="alert" data-reason=code>{text}</p>
                    <button type="button" on:click=move |_| on_retry.run(())>{move || t("ui.view.retry")}</button>
                }.into_any(),
                None => view! { <p class="message info" role="status">{move || pending.get()}</p> }.into_any(),
            }}
        </main>
    }
}

#[component]
pub fn NotFound(
    #[prop(default = Signal::derive(|| t("notfound.title")))] title: Signal<String>,
    #[prop(default = Signal::derive(|| t("nav.overview")))] label: Signal<String>,
    home: String,
) -> impl IntoView {
    view! {
        <section>
            <h1>{move || title.get()}</h1>
            <p><a href=home>{move || label.get()}</a></p>
        </section>
    }
}

#[component]
pub fn FilterSelect(
    name: &'static str,
    label: Signal<String>,
    value: RwSignal<String>,
    options: Vec<(String, Signal<String>)>,
    on_change: Callback<()>,
) -> impl IntoView {
    let id = format!("filter-{name}");
    let field_id = id.clone();
    view! {
        <label for=id>
            <span>{move || label.get()}</span>
            <crate::editors::ChoiceField id=field_id name=name label=label draft=value options=options on_edit=on_change />
        </label>
    }
}

#[component]
pub fn ErrorMessage(text: Signal<String>, detail_label: Signal<String>, detail: String) -> impl IntoView {
    view! {
        <div class="message error" role="alert">
            <p>{move || text.get()}</p>
            {(!detail.is_empty()).then(|| view! { <ErrorDetails label=detail_label detail=detail /> })}
        </div>
    }
}

#[component]
pub fn ErrorDetails(label: Signal<String>, detail: String) -> impl IntoView {
    view! {
        <details>
            <summary>{move || label.get()}</summary>
            <p class="detail">{detail}</p>
        </details>
    }
}

#[component]
pub fn TextLink(href: String, label: String, #[prop(optional)] external: bool) -> impl IntoView {
    view! {
        <a href=href rel=external.then_some("external noopener") target=external.then_some("_blank")>{label}</a>
    }
}

#[component]
pub fn RetryButton(label: String, on_retry: Callback<()>) -> impl IntoView {
    view! { <TextButton label=Signal::stored(label) on_click=on_retry /> }
}

#[derive(Clone, Copy, Default)]
pub enum TextButtonKind {
    #[default]
    Plain,
    Add,
    Remove,
    Reset,
}

#[component]
pub fn TextButton(
    label: Signal<String>,
    on_click: Callback<()>,
    #[prop(optional)] disabled: Signal<bool>,
    #[prop(optional)] kind: TextButtonKind,
) -> impl IntoView {
    let class = match kind {
        TextButtonKind::Plain => None,
        TextButtonKind::Add => Some("add"),
        TextButtonKind::Remove => Some("remove"),
        TextButtonKind::Reset => Some("reset"),
    };
    view! {
        <button type="button" class=class disabled=move || disabled.get() on:click=move |_| on_click.run(())>{move || label.get()}</button>
    }
}

pub fn login_reason(
    reason: impl Fn() -> Option<String> + Send + Sync + 'static,
    local_text: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
    failure_text: impl Fn(&str) -> String + Send + Sync + 'static,
) -> Signal<Option<(String, String)>> {
    Signal::derive(move || reason().map(|code| {
        let text = local_text(&format!("reason.{code}")).unwrap_or_else(|| failure_text(&code));
        (code, text)
    }))
}

pub fn session_reason(
    translated: fn(&str) -> bool,
    describe: fn(&crate::request::Failure) -> String,
) -> Signal<Option<(String, String)>> {
    login_reason(
        crate::session::login_reason,
        move |key| translated(key).then(|| t(key)),
        move |code| describe(&crate::request::ErrorBody {
            code: code.to_owned(), message: String::new(), params: serde_json::Value::Null,
        }.into()),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Changes,
    Problems,
}

#[component]
pub fn ScrollTable(
    kind: ListKind,
    columns: Vec<(&'static str, &'static str)>,
    children: Children,
) -> impl IntoView {
    list_table(Some(kind), columns, None, children)
}

#[component]
pub fn TableRow(#[prop(optional)] attributes: Vec<AnyAttribute>, children: Children) -> impl IntoView {
    view! { <tr {..attributes}>{children()}</tr> }
}

#[component]
pub fn ValueTable(columns: Vec<&'static str>, hidden: Signal<bool>, children: Children) -> impl IntoView {
    list_table(None, columns.into_iter().map(|label| ("", label)).collect(), Some(hidden), children)
}

fn list_table(
    kind: Option<ListKind>,
    columns: Vec<(&'static str, &'static str)>,
    hidden: Option<Signal<bool>>,
    children: Children,
) -> impl IntoView {
    let class = match kind {
        Some(ListKind::Changes) => "changes",
        Some(ListKind::Problems) => "problems",
        None => "points",
    };
    let colgroup = kind.is_some().then(|| columns.iter().map(|&(class, _)| view! { <col class=class /> }).collect_view());
    let headings = columns.into_iter().map(|(_, label)| view! { <th scope="col">{move || t(label)}</th> }).collect_view();
    view! {
        <ScrollArea hidden=hidden>
            <table class=class data-changes=(kind == Some(ListKind::Changes)).then_some("active") data-errors=(kind == Some(ListKind::Problems)).then_some("active")>
                {colgroup.map(|columns| view! { <colgroup>{columns}</colgroup> })}
                <thead><tr>{headings}</tr></thead>
                <tbody>{children()}</tbody>
            </table>
        </ScrollArea>
    }
}

#[component]
pub(crate) fn ScrollArea(#[prop(optional_no_strip)] hidden: Option<Signal<bool>>, children: Children) -> impl IntoView {
    view! { <div class="scroll" hidden=move || hidden.is_some_and(|hide| hide.get())>{children()}</div> }
}

#[component]
pub fn ProblemCells(
    name: AnyView,
    message: String,
    time: String,
    time_label: &'static str,
    #[prop(optional)] part: Option<(String, &'static str)>,
    #[prop(optional)] id: Option<String>,
) -> impl IntoView {
    view! {
        {part.map(|(part, label)| view! { <td data-label=t(label)>{abbreviated(&part)}</td> })}
        <th scope="row">{name}{id.map(|id| view! { <span class="id">{id}</span> })}</th>
        <td>{abbreviated(&message)}</td>
        <td class="time" data-label=t(time_label)>{time}</td>
    }
}

#[component]
pub fn ChangeCells(
    name: AnyView,
    id: String,
    change: String,
    time: String,
    user: String,
    #[prop(optional)] part: Option<(String, &'static str)>,
    #[prop(optional_no_strip)] sign_in: Option<String>,
) -> impl IntoView {
    view! {
        <td class="time" data-label=t("changes.time")>{time}</td>
        {part.map(|(part, label)| view! { <td class="part" data-label=t(label)>{part}</td> })}
        <th scope="row">{name}<span class="id">{id}</span></th>
        <td class="change">{change}</td>
        <td class="user" data-label=t("changes.user")>
            <span class="actor">{user}</span>
            {sign_in.map(|text| view! { <span class="sign-in">{text}</span> })}
        </td>
    }
}

#[component]
pub fn Pagination(
    page: RwSignal<i64>,
    current: i64,
    pages: i64,
    label: Signal<String>,
    summary: Signal<String>,
    newer: Signal<String>,
    older: Signal<String>,
) -> impl IntoView {
    view! {
        <nav class="pages" aria-label=move || label.get()>
            <button type="button" disabled={current == 0} on:click=move |_| page.update(|p| *p = (*p - 1).max(0))>{move || newer.get()}</button>
            <span>{move || summary.get()}</span>
            <button type="button" disabled={current + 1 >= pages} on:click=move |_| page.update(|p| *p += 1)>{move || older.get()}</button>
        </nav>
    }
}

#[component]
pub fn LoadingMessage(text: Signal<String>) -> impl IntoView {
    view! { <p class="message info" role="status">{move || text.get()}</p> }
}

/// Renders the loading, error or successful result of a page request.
pub fn request_view<T>(
    answer: RwSignal<Option<Result<T, crate::request::Failure>>>,
    loading_key: &'static str,
    failure: impl Fn(crate::request::Failure) -> AnyView,
    content: impl Fn(T) -> AnyView,
) -> impl Fn() -> AnyView
where
    T: Clone + Send + Sync + 'static,
{
    move || match answer.get() {
        None => view! { <LoadingMessage text=Signal::derive(move || t(loading_key)) /> }.into_any(),
        Some(Err(error)) => failure(error),
        Some(Ok(result)) => content(result),
    }
}

#[derive(Clone, Copy, Default)]
pub enum NoticeKind {
    #[default]
    Text,
    Status,
    Info,
    Warning,
    Error,
}

#[component]
pub fn Notice(text: String, #[prop(optional)] kind: NoticeKind) -> impl IntoView {
    let (class, role) = match kind {
        NoticeKind::Text => (None, None),
        NoticeKind::Status => (None, Some("status")),
        NoticeKind::Info => (Some("message info"), None),
        NoticeKind::Warning => (Some("message warning"), None),
        NoticeKind::Error => (Some("message error"), Some("alert")),
    };
    view! { <p class=class role=role>{text}</p> }
}

#[component]
pub fn TextParagraph(text: Signal<String>) -> impl IntoView {
    view! { <p>{move || text.get()}</p> }
}

#[component]
pub fn ValueLoading(text: String) -> impl IntoView {
    view! { <p class="loading" data-state="loading">{text}</p> }
}

#[component]
pub fn ProblemsTable(columns: Vec<(&'static str, &'static str)>, empty: bool, children: Children) -> impl IntoView {
    if empty {
        return view! { <EmptyErrors /> }.into_any();
    }
    view! { <ScrollTable kind=ListKind::Problems columns=columns>{children()}</ScrollTable> }.into_any()
}

#[component]
pub fn ChangeLogFrame(heading: AnyView, children: Children) -> impl IntoView {
    view! {
        <section class="changes-page">
            <header class="with-help">{heading}</header>
            {children()}
        </section>
    }
}

#[component]
pub fn ChangeLogFilters(children: Children) -> impl IntoView {
    view! { <div class="filters">{children()}</div> }
}

pub fn change_log_heading(links: std::sync::Arc<dyn crate::help::HelpLinks>) -> AnyView {
    let title = Signal::derive(|| t("changes.title"));
    let brief = Signal::derive(|| crate::view::level() == crate::view::Level::Beginner);
    view! {
        <crate::help::Help name=title text=Signal::derive(|| t("changes.intro")) links=links brief=brief
            caption=Some(crate::help::heading_caption(title)) />
    }.into_any()
}

pub fn change_log_columns(subject: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    [("col-time", "changes.time")].into_iter().chain(subject.iter().copied())
        .chain([("col-change", "changes.change"), ("col-user", "changes.user")]).collect()
}

pub fn problem_columns(subject: &[(&'static str, &'static str)], time: &'static str) -> Vec<(&'static str, &'static str)> {
    subject.iter().copied().chain([("col-message", "errors.message"), ("col-time", time)]).collect()
}

#[component]
pub fn UnreadProblems(text: String) -> impl IntoView {
    view! { <p class="message info" data-errors="unread">{text}</p> }
}

#[component]
pub fn ChangeLogTable(
    filters: AnyView,
    columns: Vec<(&'static str, &'static str)>,
    page: RwSignal<i64>,
    current: i64,
    page_size: i64,
    total: i64,
    empty: bool,
    children: Children,
) -> impl IntoView {
    let page_size = page_size.max(1);
    let pages = (total / page_size + i64::from(total % page_size > 0)).max(1);
    view! {
        {filters}
        {empty.then(|| view! { <p class="message info" data-changes="empty">{t("changes.empty")}</p> })}
        <ScrollTable kind=ListKind::Changes columns=columns>{children()}</ScrollTable>
        <Pagination page=page current=current pages=pages
            label=Signal::derive(|| t("changes.title"))
            summary=Signal::derive(move || tf("changes.page", &[
                ("page", (current + 1).to_string()), ("pages", pages.to_string()), ("total", total.to_string())
            ]))
            newer=Signal::derive(|| t("changes.newer")) older=Signal::derive(|| t("changes.older")) />
    }
}

#[component]
pub fn InactiveChangeLog(reason: Option<String>) -> impl IntoView {
    let reason = reason.unwrap_or_else(|| "no_database".into());
    view! { <p class="message info" data-changes="inactive" data-reason=reason.clone()>{t(&format!("changes.{reason}"))}</p> }
}

/// Mounts the application header and keeps routed content in its own scroll area.
#[component]
pub fn ApplicationLayout(header: ViewFn, children: Children) -> impl IntoView {
    view! {
        <div class="app-layout">
            {header.run()}
            <main id="main" class="app-main">{children()}</main>
        </div>
    }
}

#[component]
pub fn ApplicationShell(
    opening: Signal<bool>,
    signed_in: Signal<bool>,
    use_identity_provider: Signal<bool>,
    identity_provider: ViewFn,
    login: ViewFn,
    header: ViewFn,
    routes: ViewFn,
) -> impl IntoView {
    move || {
        if opening.get() {
            return ().into_any();
        }
        if !signed_in.get() {
            return if use_identity_provider.get() { identity_provider.run() } else { login.run() };
        }
        let routes = routes.clone();
        view! { <ApplicationLayout header=header.clone()>{routes.run()}</ApplicationLayout> }.into_any()
    }
}

#[component]
pub fn OverviewFrame(
    #[prop(optional)] first_round: Signal<bool>,
    on_pointer_down: Callback<leptos::ev::PointerEvent>,
    on_key_down: Callback<leptos::ev::KeyboardEvent>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="overview" data-first-live-round=move || first_round.get().then_some("")
            on:pointerdown=move |event| on_pointer_down.run(event)
            on:keydown=move |event| on_key_down.run(event)>
            {children()}
        </section>
    }
}

#[component]
pub fn OverviewSource(active: bool, children: Children) -> impl IntoView {
    view! { <p class="source" data-recorder={if active { "active" } else { "inactive" }}>{children()}</p> }
}

#[component]
pub fn AlarmMessage(title: String, body: String) -> impl IntoView {
    view! {
        <section class="message alarm error" role="status" aria-live="polite" data-state="error">
            <h2>{title}</h2>
            <p>{body}</p>
        </section>
    }
}
