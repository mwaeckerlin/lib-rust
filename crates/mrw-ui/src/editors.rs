//! Value fields and the shared interaction for confirming changes to a device. The application
//! validates the draft, writes the value and supplies the result.

use crate::help::{HelpCaption, attach_help};
use crate::feedback::WriteRefusal;
use crate::popover::Popover;
use crate::text::{t, tf};
use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen::JsCast;

/// Feedback and confirmation state for a value that is validated before being sent to a device.
pub struct WriteFlow<R, O> {
    pending: RwSignal<Option<Value>>,
    pub refusal: RwSignal<Option<R>>,
    pub busy: RwSignal<bool>,
    pub outcome: RwSignal<Option<O>>,
}

impl<R, O> Copy for WriteFlow<R, O> {}

impl<R, O> Clone for WriteFlow<R, O> {
    fn clone(&self) -> Self { *self }
}

impl<R: Send + Sync + 'static, O: Send + Sync + 'static> Default for WriteFlow<R, O> {
    fn default() -> Self {
        Self {
            pending: RwSignal::new(None),
            refusal: RwSignal::new(None),
            busy: RwSignal::new(false),
            outcome: RwSignal::new(None),
        }
    }
}

impl<R: Send + Sync + 'static, O: Send + Sync + 'static> WriteFlow<R, O> {
    pub fn prepare(self, validate: impl FnOnce() -> Result<Value, R>) {
        self.outcome.set(None);
        match validate() {
            Ok(value) => {
                self.refusal.set(None);
                self.pending.set(Some(value));
            }
            Err(refusal) => {
                self.pending.set(None);
                self.refusal.set(Some(refusal));
            }
        }
    }

    pub fn begin(self) -> Option<Value> {
        let value = self.pending.get_untracked()?;
        self.pending.set(None);
        self.busy.set(true);
        Some(value)
    }

    pub fn finish(self, outcome: O) {
        let _ = self.outcome.try_set(Some(outcome));
        let _ = self.busy.try_set(false);
    }

    pub fn cancel(self) { self.pending.set(None); }

    pub fn dismiss(self) {
        self.refusal.set(None);
        self.outcome.set(None);
    }

    pub fn feedback_visible(self) -> Signal<bool> {
        Signal::derive(move || self.refusal.with(Option::is_some) || self.outcome.with(Option::is_some))
    }

    pub fn feedback(
        self,
        refusal_text: impl Fn(&R) -> String + Send + Sync + 'static,
        result_view: impl Fn(O) -> AnyView + Send + Sync + 'static,
    ) -> ViewFn
    where
        R: Clone,
        O: Clone,
    {
        let refusal_text = Callback::new(move |refusal: R| refusal_text(&refusal));
        let result_view = Callback::new(result_view);
        ViewFn::from(move || view! {
            {move || self.refusal.get().map(|refusal| view! { <WriteRefusal text=refusal_text.run(refusal) /> })}
            {move || self.outcome.get().map(|result| result_view.run(result))}
        })
    }

    pub fn question(
        self,
        name: Signal<String>,
        from: impl Fn() -> String + Send + Sync + 'static,
        to: impl Fn(&Value) -> String + Send + Sync + 'static,
    ) -> Signal<Option<String>> {
        Signal::derive(move || self.pending.with(|pending| pending.as_ref().map(|value| {
            tf("edit.confirm_question", &[("name", name.get()), ("from", from()), ("to", to(value))])
        })))
    }
}

pub fn write_feedback_needs_dismissal<R, O>(
    refusal: RwSignal<Option<R>>,
    outcome: RwSignal<Option<O>>,
    keep_result: impl Fn(&O) -> bool + Send + Sync + 'static,
) -> Signal<bool>
where
    R: Send + Sync + 'static,
    O: Send + Sync + 'static,
{
    Signal::derive(move || refusal.with(Option::is_some)
        || outcome.with(|result| result.as_ref().is_some_and(&keep_result)))
}

pub(crate) fn toggle_editor(open: RwSignal<bool>, engaged: RwSignal<bool>) {
    if !(open.get_untracked() && engaged.get_untracked()) {
        open.update(|open| *open = !*open);
    }
}

/// Highlight a linked item and focus its field, opening its editor if necessary.
pub fn reveal(element_id: String) {
    request_animation_frame(move || {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else { return };
        let Some(row) = document.get_element_by_id(&element_id) else { return };
        row.scroll_into_view();
        let _ = row.set_attribute("data-revealed", "true");
        let find = |selector| row.query_selector(selector).ok().flatten().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
        match (find(".editor input, .editor select"), find("button[data-action=\"edit\"]")) {
            (Some(field), _) => {
                let _ = field.focus();
            }
            (None, Some(edit)) if edit.get_attribute("aria-expanded").as_deref() != Some("true") => edit.click(),
            _ => {}
        }
        gloo_timers::callback::Timeout::new(2000, move || {
            let _ = row.remove_attribute("data-revealed");
        }).forget();
    });
}

pub fn text_control(id: String, value: String, editable: bool, set: impl Fn(String) + 'static) -> AnyView {
    view! { <input id=id type="text" prop:value=value disabled=!editable on:input=move |ev| set(event_target_value(&ev)) /> }.into_any()
}

pub fn decimal_control(
    id: String,
    value: String,
    editable: bool,
    placeholder: Option<String>,
    set: impl Fn(String) + 'static,
) -> AnyView {
    view! {
        <input id=id type="text" class="amount" inputmode="decimal" autocomplete="off"
            placeholder=placeholder prop:value=value disabled=!editable on:input=move |ev| set(event_target_value(&ev)) />
    }.into_any()
}

pub fn date_control(id: String, value: String, editable: bool, set: impl Fn(String) + 'static) -> AnyView {
    view! { <input id=id type="date" prop:value=value disabled=!editable on:change=move |ev| set(event_target_value(&ev)) /> }.into_any()
}

/// Accepts 24:00 as the end of a day as well as the regular times of day.
pub fn time_control(id: String, value: String, editable: bool, set: impl Fn(String) + 'static) -> AnyView {
    view! {
        <input id=id type="text" class="time" inputmode="numeric" autocomplete="off"
            placeholder="07:00" prop:value=value disabled=!editable on:input=move |ev| set(event_target_value(&ev).trim().to_owned()) />
    }.into_any()
}

pub fn check_control(id: String, value: bool, editable: bool, set: impl Fn(bool) + 'static) -> AnyView {
    optional_check_control(id, Some(value), editable, set)
}

pub fn optional_check_control(id: String, value: Option<bool>, editable: bool, set: impl Fn(bool) + 'static) -> AnyView {
    view! {
        <input id=id type="checkbox" prop:checked=value.unwrap_or(false) prop:indeterminate=value.is_none()
            disabled=!editable on:change=move |event| set(event_target_checked(&event)) />
    }.into_any()
}

#[derive(Clone, Copy)]
pub enum CheckLabelKind {
    Option,
    Weekday,
}

#[component]
pub fn CheckLabel(id: String, text: String, kind: CheckLabelKind, children: Children) -> impl IntoView {
    let class = match kind { CheckLabelKind::Option => "option", CheckLabelKind::Weekday => "weekday" };
    view! { <label class=class for=id>{children()}{text}</label> }
}

#[derive(Clone, Copy)]
pub enum FormLayoutKind {
    Row,
    Template,
    Shares,
    Columns,
    Panels,
    WideFields,
    Stack,
}

#[component]
pub fn FormLayout(kind: FormLayoutKind, contents: AnyView) -> impl IntoView {
    let class = match kind {
        FormLayoutKind::Row => "schedule-row",
        FormLayoutKind::Template => "schedule-row energy-template",
        FormLayoutKind::Shares => "schedule-row shares",
        FormLayoutKind::Columns => "wide-settings-columns",
        FormLayoutKind::Panels => "schedule-panels",
        FormLayoutKind::WideFields => "wide-setting-fields",
        FormLayoutKind::Stack => "settings-stack",
    };
    view! { <div class=class>{contents}</div> }
}

pub fn select_control(
    id: String,
    value: String,
    options: Vec<(String, String)>,
    editable: bool,
    set: impl Fn(String) + 'static,
) -> AnyView {
    view! {
        <select id=id disabled=!editable on:change=move |ev| set(event_target_value(&ev))>
            {options.into_iter().map(|(key, label)| {
                let selected = key == value;
                view! { <option value=key selected=selected>{label}</option> }
            }).collect_view()}
        </select>
    }.into_any()
}

#[derive(Clone, Copy)]
pub enum FieldGroupKind {
    Inline,
    Panel,
    Schedule,
    Options,
}

#[component]
pub fn FieldGroup(
    kind: FieldGroupKind,
    legend: Signal<String>,
    contents: AnyView,
    #[prop(optional)] disabled: Signal<bool>,
) -> impl IntoView {
    let class = match kind {
        FieldGroupKind::Inline => "inline-form",
        FieldGroupKind::Panel => "form-panel",
        FieldGroupKind::Schedule => "schedule-panel",
        FieldGroupKind::Options => "option-group",
    };
    view! {
        <fieldset class=class disabled=move || disabled.get()>
            <legend>{move || legend.get()}</legend>
            {contents}
        </fieldset>
    }
}

pub fn form_panel(legend: String, contents: impl IntoView) -> AnyView {
    view! { <FieldGroup kind=FieldGroupKind::Panel legend=Signal::stored(legend) contents=contents.into_any() /> }.into_any()
}

/// An inline number field reports both the draft text and the number accepted by the browser.
#[component]
pub fn InlineNumberField(
    label: Signal<String>,
    unit: &'static str,
    value: Signal<String>,
    step: &'static str,
    min: Option<f64>,
    max: Option<f64>,
    on_input: Callback<(String, Option<f64>)>,
    #[prop(optional)] required: bool,
    #[prop(optional)] invalid: Signal<bool>,
) -> impl IntoView {
    view! {
        <label class="field">
            <span>{move || label.get()} " (" {unit} ")"</span>
            <input type="number" min=min max=max step=step required=required prop:value=move || value.get()
                aria-invalid=move || invalid.get().then_some("true")
                on:input=move |event| {
                    let input = event_target::<web_sys::HtmlInputElement>(&event);
                    let text = input.value();
                    let value = text.parse::<f64>().ok().filter(|_| input.check_validity());
                    on_input.run((text, value));
                }/>
        </label>
    }
}

/// Puts the value, its actions and the open editor in the same table cell.
#[component]
pub fn ValueCell(value: ViewFn, #[prop(optional)] actions: ViewFn, #[prop(optional)] editor: ViewFn) -> impl IntoView {
    view! {
        <td class="value">
            <div class="value-line">{value.run()}{actions.run()}</div>
            {editor.run()}
        </td>
    }
}

/// Keeps the question, write progress and feedback at the save button. A value editor focuses its
/// field on opening; the popover takes care of focusing the confirmation and restoring focus.
#[component]
pub fn WriteEditor(
    field_id: String,
    label: Signal<String>,
    question: Signal<Option<String>>,
    busy: Signal<bool>,
    unchanged: Signal<bool>,
    feedback_visible: Signal<bool>,
    explicit_dismiss: Signal<bool>,
    feedback: ViewFn,
    on_save: Callback<()>,
    on_confirm: Callback<()>,
    on_cancel: Callback<()>,
    on_dismiss_feedback: Callback<()>,
    #[prop(optional)] blocked: Signal<bool>,
    #[prop(optional_no_strip)] engaged: Option<RwSignal<bool>>,
    children: Children,
) -> impl IntoView {
    let save_button = NodeRef::<leptos::html::Button>::new();
    let open = Signal::derive(move || question.with(Option::is_some) || busy.get() || feedback_visible.get());
    let closable = Signal::derive(move || question.with(Option::is_none) && !busy.get());
    if let Some(engaged) = engaged {
        Effect::new(move |_| engaged.set(open.get()));
    }
    let dismiss = Callback::new(move |_: ()| {
        if question.with_untracked(Option::is_some) {
            on_cancel.run(());
        } else if !busy.get_untracked() {
            on_dismiss_feedback.run(());
        }
    });
    Effect::new(move |_| {
        let id = field_id.clone();
        request_animation_frame(move || {
            if let Some(field) = document().get_element_by_id(&id).and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = field.focus();
            }
        });
    });
    view! {
        <div class="editor inline-value-editor">
            {children()}
            <button type="button" class="save" node_ref=save_button on:click=move |_| on_save.run(())
                disabled=move || blocked.get() || busy.get() || unchanged.get()>
                {move || t("edit.save")}
            </button>
            <Popover anchor=save_button open=open on_dismiss=dismiss label=label closable=closable explicit_dismiss=explicit_dismiss>
                {move || question.get().map(|text| {
                    let label = text.clone();
                    view! {
                        <div class="confirm" role="alertdialog" aria-label=label aria-live="assertive">
                            <p>{text}</p>
                            <button type="button" class="primary" data-popover-focus="true" on:click=move |_| on_confirm.run(())
                                disabled=move || blocked.get()>{move || t("edit.confirm")}</button>
                            <button type="button" on:click=move |_| on_cancel.run(())>{move || t("edit.cancel")}</button>
                        </div>
                    }
                })}
                {move || busy.get().then(|| view! { <p class="message info" role="status">{t("edit.writing")}</p> })}
                {feedback.run()}
            </Popover>
        </div>
    }
}

/// A label that ends in a unit in brackets, “Price (Rp./kWh)”, as its name and its unit; any
/// other label stays whole, without a unit.
pub fn split_unit(label: &str) -> (String, Option<String>) {
    match label.strip_suffix(')').and_then(|rest| rest.rsplit_once(" (")) {
        Some((name, unit)) if !name.trim().is_empty() && !unit.trim().is_empty() && !unit.contains(['(', ')']) => (name.to_owned(), Some(unit.to_owned())),
        _ => (label.to_owned(), None),
    }
}

/// A form row aligns label/help and control/unit/`after` columns. Rows narrower than 35rem stack the control below its label.
///
/// - `label`: the name in the current language. A name that ends in a unit in brackets,
///   “Price (Rp./kWh)”, shows its name in the label and its unit beside the control (`split_unit`).
/// - `unit`: the unit beside the control where the name carries none, such as «%».
/// - `control`: the id of the control the label names. Without one the row holds several
///   controls with labels of their own, such as the days of a week, and the label names them as
///   a group.
/// - `help`: the help of the label, which receives the caption that lays out its button.
/// - `after`: what follows the control and its unit: buttons on the same line, a paragraph, a
///   message or a list on a line of its own.
/// - `field`: the `data-field` of the line, by which the application finds it.
#[component]
pub fn FormRow(
    label: Signal<String>,
    #[prop(optional)] unit: Option<String>,
    #[prop(optional)] control: Option<String>,
    #[prop(optional_no_strip)] help: Option<Callback<HelpCaption, AnyView>>,
    #[prop(optional, into)] after: ViewFn,
    #[prop(optional)] field: Option<String>,
    children: Children,
) -> impl IntoView {
    let parts = Memo::new(move |_| {
        let (name, named) = split_unit(&label.get());
        (name, unit.clone().or(named))
    });
    let name = Signal::derive(move || parts.get().0);
    let group = control.is_none();
    let caption = match help {
        Some(help) => {
            let control = StoredValue::new(control);
            let label = NodeRef::<leptos::html::Label>::new();
            help.run(Callback::new(move |trigger| view! {
                {control.get_value().map(|id| view! {
                    <label class="control-name" for=id node_ref=label>{move || name.get()}</label>
                })}
                <span class="name">{attach_help(name, trigger, move |part| {
                    let part = part.to_owned();
                    if control.with_value(Option::is_some) {
                        view! {
                            <span aria-hidden="true" on:click=move |event| {
                                event.stop_propagation();
                                if let Some(label) = label.get_untracked() {
                                    if let Some(field) = label.control() { let _ = field.focus(); }
                                    label.click();
                                }
                            }>{part}</span>
                        }.into_any()
                    } else {
                        part.into_any()
                    }
                })}</span>
            }.into_any()))
        }
        None => match control {
            Some(id) => view! { <label for=id><span class="name">{move || name.get()}</span></label> }.into_any(),
            None => view! { <span class="label"><span class="name">{move || name.get()}</span></span> }.into_any(),
        }
    };
    view! {
        <div class="form-row" data-field=field>
            <div class="form-label">{caption}</div>
            <div class="form-value" role=group.then_some("group") aria-label=move || group.then(|| name.get())>
                {children()}
                {move || parts.get().1.map(|unit| view! { <span class="unit">{unit}</span> })}
                {after.run()}
            </div>
        </div>
    }
}

/// A number field with its unit beside it: a text input, so the minus sign and the decimal mark of
/// the language can be typed and pasted as they are shown.
#[component]
pub fn NumberField(id: String, label: Signal<String>, draft: RwSignal<String>, unit: String, on_edit: Callback<()>) -> impl IntoView {
    view! {
        <span class="number">
            <input
                id=id
                class="amount"
                type="text"
                inputmode="decimal"
                autocomplete="off"
                spellcheck="false"
                aria-label=move || label.get()
                prop:value=move || draft.get()
                on:input=move |ev| {
                    draft.set(event_target_value(&ev));
                    on_edit.run(());
                }
            />
            <span class="unit">{unit}</span>
        </span>
    }
}

/// A time of day in the browser's local display format.
#[component]
pub fn TimeField(id: String, label: Signal<String>, draft: RwSignal<String>, on_edit: Callback<()>) -> impl IntoView {
    view! {
        <input id=id class="time" type="time" aria-label=move || label.get() prop:value=move || draft.get()
            on:input=move |ev| {
                draft.set(event_target_value(&ev));
                on_edit.run(());
            }
        />
    }
}

/// A choice of options: each with the value it writes and its label in the current language.
#[component]
pub fn ChoiceField(
    id: String, label: Signal<String>, draft: RwSignal<String>, options: Vec<(String, Signal<String>)>, on_edit: Callback<()>,
    #[prop(optional)] name: Option<&'static str>,
) -> impl IntoView {
    view! { <ChoiceSelect id=id name=name label=label value=draft.into() options=options
        on_change=Callback::new(move |value| { draft.set(value); on_edit.run(()); }) /> }
}

#[component]
pub fn ChoiceSelect(
    #[prop(optional)] id: Option<String>,
    #[prop(optional_no_strip)] name: Option<&'static str>,
    label: Signal<String>,
    value: Signal<String>,
    options: Vec<(String, Signal<String>)>,
    on_change: Callback<String>,
) -> impl IntoView {
    view! {
        <select
            id=id
            name=name
            aria-label=move || label.get()
            prop:value=move || value.get()
            on:change=move |event| on_change.run(event_target_value(&event))
        >
            {options
                .into_iter()
                .map(|(key, text)| {
                    let selected = key.clone();
                    view! { <option value=key selected=move || value.get() == selected>{move || text.get()}</option> }
                })
                .collect_view()}
        </select>
    }
}

#[component]
pub fn LabeledChoice(
    name: &'static str,
    label: Signal<String>,
    value: Signal<String>,
    options: Vec<(String, Signal<String>)>,
    on_change: Callback<String>,
) -> impl IntoView {
    view! {
        <label>{move || label.get()}
            <ChoiceSelect name=Some(name) label=label value=value options=options on_change=on_change />
        </label>
    }
}

/// A switch with the text of its state beside it.
#[component]
pub fn SwitchField(id: String, label: Signal<String>, checked: RwSignal<bool>, text: Signal<String>, on_edit: Callback<()>) -> impl IntoView {
    view! {
        <label class="switch">
            <input
                id=id
                type="checkbox"
                role="switch"
                aria-label=move || label.get()
                prop:checked=move || checked.get()
                on:change=move |ev| {
                    checked.set(event_target_checked(&ev));
                    on_edit.run(());
                }
            />
            <span>{move || text.get()}</span>
        </label>
    }
}

#[cfg(test)]
mod tests {
    use super::split_unit;

    #[test]
    fn a_unit_in_brackets_at_the_end_of_a_label_stands_apart_and_every_other_label_stays_whole() {
        assert_eq!(split_unit("Preis (Rp./kWh)"), ("Preis".to_owned(), Some("Rp./kWh".to_owned())));
        assert_eq!(split_unit("Temperaturfühler zusammenfassen bis (Kelvin)"), ("Temperaturfühler zusammenfassen bis".to_owned(), Some("Kelvin".to_owned())));
        assert_eq!(split_unit("Taux de taxe sur la valeur ajoutée (%)"), ("Taux de taxe sur la valeur ajoutée".to_owned(), Some("%".to_owned())));
        for whole in ["Bezeichnung", "(kW)", "Preis ()", "Preis (Rp./kWh", "Preis (a (b))", "Preis (Rp.) netto"] {
            assert_eq!(split_unit(whole), (whole.to_owned(), None), "{whole}");
        }
    }
}
