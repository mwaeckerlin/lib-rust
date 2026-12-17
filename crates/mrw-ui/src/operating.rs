//! Shared operating settings fields and form behaviour.

use crate::{editors::FormRow, help::HelpCaption, text::{t, tf}};
use leptos::prelude::*;
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, time::Duration};
use wasm_bindgen::JsCast;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct OperatingField {
    pub name: String,
    pub default: String,
    pub variable: Option<String>,
    pub value: String,
    pub source: String,
    #[serde(default)]
    pub kind: Value,
}

impl OperatingField {
    fn empty_is_unlimited(&self) -> bool {
        self.kind.get("retention").is_some() || self.kind.get("limit").is_some()
    }

    fn fallback(&self) -> String {
        self.variable.clone().unwrap_or_else(|| self.default.clone())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct OperatingAnswer {
    pub enabled: bool,
    pub reason: Option<String>,
    pub may_configure: bool,
    pub fields: Vec<OperatingField>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    text: String,
    reset: bool,
}

pub type Drafts = BTreeMap<String, Draft>;

pub fn drafts_of(fields: &[OperatingField]) -> Drafts {
    fields.iter().map(|field| (field.name.clone(), Draft { text: field.value.clone(), reset: false })).collect()
}

fn change(field: &OperatingField, draft: &Draft) -> Option<Value> {
    if draft.reset {
        (field.source == "dialog").then_some(Value::Null)
    } else {
        (draft.text.trim() != field.value.trim()).then(|| Value::String(draft.text.clone()))
    }
}

pub fn operating_changes(fields: &[OperatingField], drafts: &Drafts) -> BTreeMap<String, Value> {
    fields.iter().filter_map(|field| Some((field.name.clone(), change(field, drafts.get(&field.name)?)?))).collect()
}

/// Adopt the server's accepted values only where the draft still matches the submitted revision.
pub fn acknowledge_drafts(current: &mut Drafts, sent: &Drafts, fields: &[OperatingField]) {
    for (name, accepted) in drafts_of(fields) {
        if current.get(&name) == sent.get(&name) && current.get(&name) != Some(&accepted) {
            current.insert(name, accepted);
        }
    }
}

pub fn input_id(name: &str) -> String {
    format!("operating-{name}")
}

fn shown(value: &str) -> String {
    if value.trim().is_empty() { t("operating.unlimited") } else { value.to_owned() }
}

pub type FieldHelp = Callback<(String, Signal<String>, HelpCaption), AnyView>;

#[component]
pub fn OperatingFields<E>(
    answer: OperatingAnswer,
    groups: &'static [(&'static str, &'static [&'static str])],
    applied: Callback<String, Option<OperatingField>>,
    drafts: RwSignal<Drafts>,
    errors: RwSignal<BTreeMap<String, E>>,
    help: FieldHelp,
    show_error: Callback<E, AnyView>,
) -> impl IntoView
where
    E: Clone + Send + Sync + 'static,
{
    let note = match (&answer.reason, answer.may_configure) {
        (Some(reason), _) => Some(view! {
            <p class="message info" data-operating="off" data-reason=reason.clone()>{t(&format!("operating.off_{reason}"))}</p>
        }.into_any()),
        (None, false) => Some(view! {
            <p class="message info" data-operating="read_only" data-reason="forbidden">{t("operating.forbidden")}</p>
        }.into_any()),
        (None, true) => None,
    };
    let editable = answer.may_configure;
    let fields = answer.enabled.then(|| {
        let mut remaining = answer.fields;
        let mut sections: Vec<(&str, Vec<OperatingField>)> = groups.iter().map(|(key, names)| {
            let members = names.iter().filter_map(|name| {
                remaining.iter().position(|field| field.name == *name).map(|index| remaining.remove(index))
            }).collect();
            (*key, members)
        }).collect();
        sections.push(("operating.group_other", remaining));
        sections.into_iter().filter(|(_, members)| !members.is_empty()).map(|(key, members)| {
            let heading = format!("operating-{}", key.trim_start_matches("operating."));
            let labelled_by = heading.clone();
            let rows = members.into_iter().map(|field| {
                let name = StoredValue::new(field.name.clone());
                let applied = Signal::derive(move || applied.run(name.get_value()).unwrap_or_else(|| field.clone()));
                let invalid = Signal::derive(move || errors.with(|errors| errors.contains_key(&name.get_value())));
                let error = ViewFn::from(move || move || errors.with(|errors| errors.get(&name.get_value()).cloned())
                    .map(|error| show_error.run(error)));
                view! { <OperatingFieldRow name=name.get_value() applied=applied editable=editable drafts=drafts invalid=invalid help=help error=error /> }
            }).collect_view();
            view! {
                <section class="operating-group" aria-labelledby=labelled_by>
                    <h2 id=heading>{t(key)}</h2>
                    <div class="operating-fields">{rows}</div>
                </section>
            }
        }).collect_view()
    });
    view! {
        {note}
        <div class="operating" data-operating=if answer.enabled { "on" } else { "off" }>{fields}</div>
    }
}

#[component]
pub fn OperatingFieldRow(
    name: String,
    applied: Signal<OperatingField>,
    editable: bool,
    drafts: RwSignal<Drafts>,
    invalid: Signal<bool>,
    help: FieldHelp,
    error: ViewFn,
) -> impl IntoView {
    let id = input_id(&name);
    let input_name = name.clone();
    let setting = StoredValue::new(name);
    let label = Signal::derive(move || t(&format!("operating.{}", setting.get_value())));
    let draft = move || drafts.with(|drafts| drafts.get(&setting.get_value()).cloned().unwrap_or_default());
    let edit = move |text| drafts.update(|drafts| {
        drafts.insert(setting.get_value(), Draft { text, reset: false });
    });
    let reset = move |_| drafts.update(|drafts| {
        drafts.insert(setting.get_value(), Draft { text: applied.with(OperatingField::fallback), reset: true });
    });
    let changed = move || applied.with(|field| change(field, &draft()).is_some().to_string());
    let source = move || applied.with(|field| {
        if draft().reset {
            tf("operating.reset_pending", &[("value", shown(&field.fallback()))])
        } else {
            t(&format!("operating.source_{}", field.source))
        }
    });
    let fallback_note = move || applied.with(|field| {
        if field.source != "dialog" { return None; }
        let text = match field.variable.as_ref() {
            Some(value) => tf("operating.variable_is", &[("value", shown(value))]),
            None => tf("operating.default_is", &[("value", shown(&field.default))]),
        };
        Some(format!(" · {text}"))
    });
    let reset_text = move || applied.with(|field| {
        t(if field.variable.is_some() { "operating.reset" } else { "operating.reset_default" })
    });
    let after = move || {
        let reset_button = move || (editable && applied.with(|field| field.source == "dialog")).then(|| view! {
            <button type="button" class="reset" disabled=move || draft().reset on:click=reset>{reset_text}</button>
        });
        view! {
            {reset_button}
            <p class="source note">
                <span data-field="source">{source}</span>
                {fallback_note}
                " · "
                <code>{setting.get_value()}</code>
            </p>
            {error.run()}
        }
    };
    let caption = Callback::new(move |caption| help.run((format!("help.operating.{}", setting.get_value()), label, caption)));
    view! {
        <div class="operating-field" data-setting=setting.get_value() data-source=move || applied.get().source data-changed=changed>
            <FormRow label=label control=id.clone() help=Some(caption) after=after>
                <input id=id name=input_name
                    placeholder=move || applied.with(|field| if field.empty_is_unlimited() { t("operating.unlimited") } else { shown(&field.value) })
                    disabled=!editable aria-invalid=move || invalid.get().then_some("true")
                    prop:value=move || draft().text on:input=move |ev| edit(event_target_value(&ev)) />
            </FormRow>
        </div>
    }
}

#[component]
pub fn SettingsFrame(children: Children) -> impl IntoView {
    view! {
        <section class="operating-page">
            <h1>{move || t("operating.title")}</h1>
            {children()}
        </section>
    }
}

#[component]
pub fn SettingsSection(id: &'static str, heading: &'static str, title: Signal<String>, children: Children) -> impl IntoView {
    view! {
        <section class="settings-section" id=id aria-labelledby=heading>
            <h2 id=heading tabindex="-1">{move || title.get()}</h2>
            {children()}
        </section>
    }
}

#[component]
pub fn ShowAllSettings(label: Signal<String>, on_show: Callback<()>) -> impl IntoView {
    view! {
        <p class="actions">
            <crate::pages::TextButton label=label on_click=on_show attr:data-action="show-all-settings" />
        </p>
    }
}

#[component]
pub fn ServiceConnection(
    title: Signal<String>,
    state: String,
    text: String,
    #[prop(optional_no_strip)] reset_label: Option<Signal<String>>,
    busy: Signal<bool>,
    on_reset: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="service-connection" data-recorder-login=state>
            <h2>{move || title.get()}</h2>
            <div class="service-connection-status">
                <p data-field="recorder-login" role="status">{text}</p>
                {reset_label.map(|label| view! {
                    <crate::pages::TextButton kind=crate::pages::TextButtonKind::Reset label=label disabled=busy on_click=on_reset />
                })}
            </div>
            {children()}
        </section>
    }
}

#[component]
pub fn SettingsDraft(
    #[prop(optional)] disabled: Signal<bool>,
    #[prop(into)] service: ViewFn,
    #[prop(optional, into)] additional: ViewFn,
) -> impl IntoView {
    view! {
        <fieldset class="settings-draft" disabled=move || disabled.get()>
            <div class="service-settings">{service.run()}</div>
            {additional.run()}
        </fieldset>
    }
}

#[component]
pub fn SettingsForm(
    dirty: Signal<bool>,
    saved: Signal<bool>,
    on_edit: Callback<()>,
    on_save: Callback<()>,
    #[prop(optional, into)] notice: ViewFn,
    children: Children,
) -> impl IntoView {
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let clear_timer = move || {
        if let Some(Some(handle)) = timer.try_get_value() { handle.clear(); }
        let _ = timer.try_set_value(None);
    };
    on_cleanup(clear_timer);
    let save = move || {
        clear_timer();
        on_save.run(());
    };
    let edited = move || {
        on_edit.run(());
        clear_timer();
        if dirty.get_untracked() {
            timer.set_value(set_timeout_with_handle(move || on_save.run(()), Duration::from_millis(700)).ok());
        }
    };
    view! {
        <form class="settings-form" novalidate=true
            on:submit=move |event| { event.prevent_default(); save(); }
            on:input=move |_| edited() on:change=move |_| edited() on:click=move |_| edited()
            on:keydown=move |event| {
                if event.key() == "Enter" && !event.is_composing()
                    && event.target().and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                        .is_some_and(|input| matches!(input.type_().as_str(), "text" | "number")) {
                    event.prevent_default();
                    save();
                }
            }
            on:focusout=move |event| {
                let inside = event.related_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|element| element.closest(".settings-form").ok().flatten().is_some());
                if !inside { save(); }
            }>
            {children()}
            <p class="form-state" role="status" data-state=move || if dirty.get() { "unsaved" } else if saved.get() { "saved" } else { "clean" }>
                {move || if dirty.get() { t("operating.unsaved") } else if saved.get() { t("operating.saved") } else { String::new() }}
            </p>
            {notice.run()}
        </form>
    }
}
