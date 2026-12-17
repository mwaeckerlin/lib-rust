use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[component]
pub fn HistoryPanel(
    id: &'static str,
    title: Signal<String>,
    open: bool,
    on_toggle: Callback<bool>,
    dates: AnyView,
    children: Children,
) -> impl IntoView {
    view! {
        <details class="report-detail" open=open on:toggle=move |event: web_sys::Event| {
            if let Some(details) = event.target().and_then(|target| target.dyn_into::<web_sys::HtmlDetailsElement>().ok()) {
                on_toggle.run(details.open());
            }
        }>
            <summary id=id>{move || title.get()}</summary>
            <div class="history-dates">{dates}</div>
            {children()}
        </details>
    }
}

pub struct StateInterval {
    pub start: i64,
    pub end: i64,
    pub code: Option<String>,
    pub from: String,
    pub to: String,
    pub label: String,
}

#[component]
pub fn HistoryTable(
    series: String,
    caption: String,
    columns: [String; 3],
    rows: Vec<StateInterval>,
    gap_note: Option<String>,
) -> impl IntoView {
    view! {
        <table data-history-series=series>
            <caption>{caption}</caption>
            <thead><tr>{columns.into_iter().map(|label| view! { <th scope="col">{label}</th> }).collect_view()}</tr></thead>
            <tbody>{rows.into_iter().map(|row| view! {
                <tr data-at=row.start data-until=row.end data-state-code=row.code>
                    <td>{row.from}</td><td>{row.to}</td><td>{row.label}</td>
                </tr>
            }).collect_view()}</tbody>
        </table>
        {gap_note.map(|note| view! { <small>{note}</small> })}
    }
}

#[component]
pub fn EmptyHistory(text: String, #[prop(optional)] series: Option<String>) -> impl IntoView {
    view! { <p data-history-series=series>{text}</p> }
}
