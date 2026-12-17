use crate::pages::ScrollArea;
use leptos::attr::any_attribute::AnyAttribute;
use leptos::prelude::*;

#[component]
pub fn SummaryTable(
    leading_column: String,
    headings: Vec<String>,
    labelled_by: &'static str,
    #[prop(optional)] table_class: &'static str,
    #[prop(optional)] table_attributes: Vec<AnyAttribute>,
    rows: AnyView,
    #[prop(optional_no_strip)] footer: Option<AnyView>,
) -> impl IntoView {
    let class = if table_class.is_empty() { "responsive-summary".to_owned() } else { format!("{table_class} responsive-summary") };
    view! {
        <ScrollArea>
            <table class=class aria-labelledby={labelled_by} {..table_attributes}>
                <thead><tr>
                    <th scope="col">{leading_column}</th>
                    {headings.into_iter().map(|heading| view! {
                        <th class="num" scope="col">{heading}</th>
                    }).collect_view()}
                </tr></thead>
                <tbody>{rows}</tbody>
                {footer.map(|row| view! { <tfoot>{row}</tfoot> })}
            </table>
        </ScrollArea>
    }
}

#[component]
pub fn SummaryRow(label: AnyView, children: Children) -> impl IntoView {
    view! {
        <tr data-summary-row="">
            <th scope="row">{label}</th>
            {children()}
        </tr>
    }
}

#[component]
pub fn SummaryValue(
    field: &'static str,
    label: String,
    value: Option<(f64, String)>,
    priority: Option<&'static str>,
    partial: bool,
) -> impl IntoView {
    let raw = value.as_ref().map(|(number, _)| number.to_string());
    let missing = value.is_none().then_some("missing");
    let text = value.map_or_else(|| "—".to_owned(), |(_, formatted)| formatted);
    view! {
        <td class="num" data-field=field data-label=label data-priority=priority
            data-value=raw data-state=missing data-partial=partial.then_some("true")>
            <span class="report-amount">{text}</span>
        </td>
    }
}
