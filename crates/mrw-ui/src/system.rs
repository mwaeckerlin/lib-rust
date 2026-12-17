use crate::{board::{CardTitle, CardTitleLevel, EditableLabel}, pages::{ScrollArea, SystemFacts}, text::{abbreviated, table_label}};
use leptos::prelude::*;

#[component]
pub fn SystemFields(children: Children) -> impl IntoView {
    view! { <dl>{children()}</dl> }
}

pub fn system_field(field: impl Into<String>, label: impl IntoView, value: impl IntoView) -> impl IntoView {
    field_row(field.into(), label, value, None)
}

pub fn system_status_field(
    field: impl Into<String>,
    label: impl IntoView,
    state: Signal<Option<(&'static str, String)>>,
) -> impl IntoView {
    field_row(field.into(), label, move || state.with(|state| state.as_ref().map(|(_, text)| text.clone())),
        Some(Signal::derive(move || state.with(|state| state.as_ref().map(|(kind, _)| *kind)))))
}

fn field_row(
    field: String,
    label: impl IntoView,
    value: impl IntoView,
    state: Option<Signal<Option<&'static str>>>,
) -> impl IntoView {
    view! {
        <dt>{label}</dt>
        <dd data-field=field class=state.map(|_| "dot") data-state=move || state.and_then(|state| state.get())>{value}</dd>
    }
}

pub struct MeasurementAvailability {
    pub key: &'static str,
    pub label_key: String,
    pub name: Signal<String>,
    pub text: Signal<String>,
    pub availability: Option<Signal<&'static str>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MeasurementScope {
    System,
    Source,
}

#[component]
pub fn AvailabilityList(scope: MeasurementScope, measurements: Vec<MeasurementAvailability>) -> impl IntoView {
    view! {
        <SystemFields>
            {measurements.into_iter().map(|measurement| {
                let MeasurementAvailability { key, label_key, name, text, availability } = measurement;
                view! {
                    <dt><EditableLabel value=name label_key=label_key /></dt>
                    <dd data-measurement=(scope == MeasurementScope::System).then_some(key)
                        data-source-measurement=(scope == MeasurementScope::Source).then_some(key)
                        data-availability=move || availability.map(|state| state.get())>{move || text.get()}</dd>
                }
            }).collect_view()}
        </SystemFields>
    }
}

#[component]
pub fn SourceMeasurements(title: String, measurements: Vec<MeasurementAvailability>) -> impl IntoView {
    view! {
        <details class="source-measurements">
            <summary>{title}</summary>
            <AvailabilityList scope=MeasurementScope::Source measurements=measurements />
        </details>
    }
}

#[component]
pub fn SourcesSection(title: Signal<String>, status: ViewFn, children: Children) -> impl IntoView {
    view! {
        <section class="sources">
            <CardTitle level=CardTitleLevel::Section>{move || title.get()}</CardTitle>
            {status.run()}
            <SystemFacts>{children()}</SystemFacts>
        </section>
    }
}

#[component]
pub fn SourceOff(text: String) -> impl IntoView {
    view! { <p class="muted" data-field="state">{text}</p> }
}

fn scroll(content: impl IntoView) -> impl IntoView {
    let content = content.into_any();
    view! { <ScrollArea>{content}</ScrollArea> }
}

pub struct RegisterGroup {
    pub key: &'static str,
    pub heading: String,
    pub values: Signal<Vec<(String, String)>>,
}

#[component]
pub fn RegisterTable(
    title: String,
    columns: [String; 2],
    groups: Vec<RegisterGroup>,
    refused: Signal<Option<String>>,
    hidden: Signal<bool>,
) -> impl IntoView {
    let [address, value] = columns;
    let table = view! {
        <table>
            <thead><tr><th scope="col">{address}</th><th scope="col">{value}</th></tr></thead>
            {groups.into_iter().map(|group| {
                let RegisterGroup { key, heading, values } = group;
                view! {
                    <tbody data-table=key>
                        <tr><th scope="rowgroup" colspan="2">{heading}</th></tr>
                        {move || values.get().into_iter().map(|(address, value)| {
                            let register = address.clone();
                            view! { <tr data-register=register><td>{address}</td><td class="value">{value}</td></tr> }
                        }).collect_view()}
                    </tbody>
                }
            }).collect_view()}
        </table>
    };
    view! {
        <details class="registers" hidden=move || hidden.get()>
            <summary>{title}</summary>
            {move || refused.get().map(|text| view! { <p class="message info" data-registers="refused">{text}</p> })}
            {scroll(table)}
        </details>
    }
}

pub struct InactiveDatapoint {
    pub unit: String,
    pub id: u32,
    pub unit_name: Signal<String>,
    pub label: AnyView,
}

#[component]
pub fn InactiveDatapoints(columns: [String; 2], rows: Vec<InactiveDatapoint>) -> impl IntoView {
    let [unit, datapoint] = columns;
    (!rows.is_empty()).then(|| scroll(view! {
        <table class="inactive-datapoints">
            <thead><tr><th scope="col">{unit}</th><th scope="col">{datapoint}</th></tr></thead>
            <tbody>{rows.into_iter().map(|row| {
                let InactiveDatapoint { unit, id, unit_name, label } = row;
                view! {
                    <tr data-unit=unit data-datapoint=id>
                        <th scope="row">{move || unit_name.get()}</th>
                        <td>{label} " " <small class="id">{id}</small></td>
                    </tr>
                }
            }).collect_view()}</tbody>
        </table>
    }))
}

pub struct InventoryUnit {
    pub key: String,
    pub name: String,
    pub href: String,
    pub designation: Option<String>,
    pub address: String,
    pub label: Option<String>,
    pub status: AnyView,
}

fn inventory_table(enabled: bool, columns: [String; 4], rows: Vec<InventoryUnit>) -> Option<impl IntoView> {
    let [unit, address_label, label_heading, state] = columns;
    let has_rows = !rows.is_empty();
    let body = rows.into_iter().map(|row| {
        let InventoryUnit { key, name, href, designation, address, label, status } = row;
        let label_name = label.as_ref().map(|_| label_heading.clone());
        view! {
            <tr data-unit=key data-enabled=enabled.to_string()>
                <th scope="row"><a href=href>{table_label(&name)}</a>
                    {designation.map(|kind| view! { <small class="unit-designation">{kind}</small> })}</th>
                <td data-label=address_label.clone()>{address}</td>
                <td data-label=label_name>{label.map(|label| abbreviated(&label))}</td>
                <td>{status}</td>
            </tr>
        }
    }).collect_view();
    has_rows.then(|| scroll(view! {
        <table class=if enabled { "units enabled" } else { "units disabled" }>
            <colgroup><col class="col-unit" /><col class="col-address" /><col class="col-label" /><col class="col-state" /></colgroup>
            <thead><tr>
                <th scope="col">{unit}</th>
                <th scope="col">{address_label}</th>
                <th scope="col">{label_heading}</th>
                <th scope="col">{state}</th>
            </tr></thead>
            <tbody>{body}</tbody>
        </table>
    }))
}

#[component]
pub fn DeviceInventory(
    titles: [String; 2],
    columns: [String; 4],
    enabled: Vec<InventoryUnit>,
    disabled: Vec<InventoryUnit>,
    warning: Option<String>,
    enabled_details: ViewFn,
    disabled_details: ViewFn,
) -> impl IntoView {
    let [enabled_title, disabled_title] = titles;
    view! {
        {warning.map(|text| view! { <p class="message warning">{text}</p> })}
        {inventory_table(true, columns.clone(), enabled).map(|table| view! {
            <section class="system-unit-card" aria-labelledby="system-enabled">
                <CardTitle level=CardTitleLevel::Section id="system-enabled">{enabled_title}</CardTitle>
                {table}
                {enabled_details.run()}
            </section>
        })}
        <section class="system-unit-card" aria-labelledby="system-disabled">
            <CardTitle level=CardTitleLevel::Section id="system-disabled">{disabled_title}</CardTitle>
            {inventory_table(false, columns, disabled)}
            {disabled_details.run()}
        </section>
    }
}

pub struct ModelLinks {
    pub key: String,
    pub summary: String,
    pub links: Vec<(String, String)>,
}

#[component]
pub fn ModelCatalogue(title: Signal<String>, models: Vec<ModelLinks>) -> impl IntoView {
    view! {
        <section class="system-models">
            <CardTitle level=CardTitleLevel::Section>{move || title.get()}</CardTitle>
            <ul class="models">{models.into_iter().map(|model| view! {
                <li>
                    <details class="model" data-model=model.key>
                        <summary>{model.summary}</summary>
                        <ul class="instances">{model.links.into_iter().map(|(href, label)| view! {
                            <li><a href=href>{label}</a></li>
                        }).collect_view()}</ul>
                    </details>
                </li>
            }).collect_view()}</ul>
        </section>
    }
}

#[component]
pub fn CatalogueSummary(title: Signal<String>, summary: Signal<String>) -> impl IntoView {
    view! {
        <section class="system-catalogue">
            <CardTitle level=CardTitleLevel::Section>{move || title.get()}</CardTitle>
            <p>{move || summary.get()}</p>
        </section>
    }
}

#[component]
pub fn InventoryLayout(primary: AnyView, catalogue: AnyView, children: Children) -> impl IntoView {
    view! {
        <div class="system-tools">
            <div class="system-column">{primary}</div>
            <div class="system-column">{catalogue}</div>
        </div>
        <div class="system-inventory">{children()}</div>
    }
}

#[component]
pub fn DeviceLayout(
    key: String,
    heading: AnyView,
    status: ViewFn,
    designation: Signal<Option<String>>,
    detail: ViewFn,
    groups: AnyView,
    #[prop(optional)] history: ViewFn,
) -> impl IntoView {
    view! {
        <section class="unit" data-unit=key>
            <header class="device-heading">
                <div class="device-identity">
                    <div class="device-name">
                        {heading}
                        <span class="device-operation" role="status">{move || status.run()}</span>
                    </div>
                    {move || designation.get().map(|kind| view! { <small class="unit-designation">{kind}</small> })}
                    {move || detail.run()}
                </div>
            </header>
            <div class="unit-groups">{groups}</div>
            {history.run()}
        </section>
    }
}

#[component]
pub fn DatapointTable(
    heading_id: String,
    title: Signal<String>,
    columns: Vec<(&'static str, &'static str)>,
    hidden: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let labelled_by = heading_id.clone();
    view! {
        <section class="datapoints" aria-labelledby=labelled_by hidden=move || hidden.get()>
            <h2 id=heading_id>{move || title.get()}</h2>
            <ScrollArea>
                <table class="datapoints-table">
                    <colgroup>{columns.iter().map(|&(class, _)| view! { <col class=class /> }).collect_view()}</colgroup>
                    <thead><tr>{columns.into_iter().map(|(_, key)| view! { <th scope="col">{move || crate::text::t(key)}</th> }).collect_view()}</tr></thead>
                    <tbody>{children()}</tbody>
                </table>
            </ScrollArea>
        </section>
    }
}

#[component]
pub fn DeviceIndicator(state: &'static str, label: String, tooltip: bool) -> impl IntoView {
    if tooltip {
        let accessible_label = label.clone();
        view! {
            <span class="device-status device-indicator dot" data-state=state role="img" tabindex="0" aria-label=accessible_label>
                <span class="device-status-tip" aria-hidden="true">{label}</span>
            </span>
        }.into_any()
    } else {
        view! { <span class="device-status dot" data-state=state>{label}</span> }.into_any()
    }
}

#[component]
pub fn DatapointRow(label: AnyView, range: Signal<String>, children: Children) -> impl IntoView {
    view! {
        <tr>
            <th scope="row"><span class="point-label">{label}</span></th>
            {children()}
            <td class="range">{move || range.get()}</td>
        </tr>
    }
}

#[component]
pub fn DatapointActions(children: Children) -> impl IntoView {
    view! { <span class="row-actions">{children()}</span> }
}
