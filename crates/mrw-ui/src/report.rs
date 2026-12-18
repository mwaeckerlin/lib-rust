use leptos::prelude::*;

#[component]
pub fn ReportFrame(
    title: Signal<String>,
    heading: &'static str,
    period: AnyView,
    #[prop(optional)] on_focus_change: Option<Callback<()>>,
    on_pointer_down: Callback<leptos::ev::PointerEvent>,
    on_key_down: Callback<leptos::ev::KeyboardEvent>,
    children: Children,
) -> impl IntoView {
    let focus_changed = move |_| {
        if let Some(callback) = on_focus_change { callback.run(()); }
    };
    view! {
        <section class="report-page" on:focusout=focus_changed on:focusin=focus_changed
            on:pointerdown=move |event| on_pointer_down.run(event) on:keydown=move |event| on_key_down.run(event)>
            <div class="page-head"><h1 id=heading>{move || title.get()}</h1>{period}</div>
            {children()}
        </section>
    }
}
#[component]
pub fn ReportGrid(children: Children) -> impl IntoView {
    view! { <div class="grid">{children()}</div> }
}

#[component]
pub fn ReportSectionTitle(title: String) -> impl IntoView {
    view! { <h2>{title}</h2> }
}

#[component]
pub fn ReportAction(text: String, href: String, label: String) -> impl IntoView {
    view! { <p class="facts">{text} " " <a href=href>{label}</a></p> }
}

#[component]
pub fn TemplateDetails(conditions: AnyView, contents: AnyView) -> impl IntoView {
    view! { <div class="template-details"><div class="energy-conditions">{conditions}</div>{contents}</div> }
}

#[component]
pub fn DetailList(items: AnyView) -> impl IntoView {
    view! { <ul class="muted-detail-list">{items}</ul> }
}

#[component]
pub fn DetailItem(title: String, detail: String, #[prop(optional)] action: Option<AnyView>) -> impl IntoView {
    view! { <li>{title} ": " {detail} {action.map(|view| view! { " " {view} })}</li> }
}

#[component]
pub fn ConditionList(values: Vec<(String, String)>) -> impl IntoView {
    view! {
        <ul class="energy-conditions">{values.into_iter().map(|(label, value)| view! {
            <li><strong>{label}</strong> ": " {value}</li>
        }).collect_view()}</ul>
    }
}

#[derive(Clone, Copy)]
pub enum AnnotationKind {
    Explanation,
    Condition,
}

impl AnnotationKind {
    fn class(self) -> &'static str {
        match self { Self::Explanation => "explanation", Self::Condition => "condition" }
    }
}

#[component]
pub fn DetailNote(text: String, kind: AnnotationKind) -> impl IntoView {
    view! { <p class=kind.class()>{text}</p> }
}

#[component]
pub fn InlineNote(text: String, #[prop(optional)] kind: Option<AnnotationKind>) -> impl IntoView {
    view! { <span class=kind.map(AnnotationKind::class)>{text}</span> }
}

#[component]
pub fn SourceCitation(href: String, label: String, publisher: String, edition: String) -> impl IntoView {
    view! {
        <p class="report-source">
            <a href=href target="_blank" rel="noopener">{label}</a> " · " {publisher} " · " {edition}
        </p>
    }
}

#[component]
pub fn ReportInformation(text: String) -> impl IntoView {
    view! {
        <div class="message info">{crate::help::blocks(&text).into_iter().map(|block| match block {
            crate::help::Block::Paragraph(text) => view! { <p>{crate::text::abbreviated(&text)}</p> }.into_any(),
            crate::help::Block::List(items) => view! { <ul>{items.into_iter().map(|item| view! {
                <li>{crate::text::abbreviated(&item)}</li>
            }).collect_view()}</ul> }.into_any(),
        }).collect_view()}</div>
    }
}
