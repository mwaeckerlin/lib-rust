use crate::{
    actions::EditValueButton,
    board::EditableLabel,
    editors::{ValueCell, toggle_editor},
    feedback::LevelSwitchNotice,
    popover::Popover,
    system::DatapointActions,
    text::{t, tf},
    view::{Level, set_level},
};
use leptos::prelude::*;

#[component]
pub fn ControlFrame(heading: Signal<String>, children: Children) -> impl IntoView {
    view! {
        <section class="control-page">
            <h1>{move || heading.get()}</h1>
            {children()}
        </section>
    }
}

#[component]
pub fn SourceSection(
    id: String,
    title: Signal<String>,
    status: Signal<Option<(&'static str, String)>>,
    children: Children,
) -> impl IntoView {
    let heading = format!("source-{id}");
    let labelled_by = heading.clone();
    view! {
        <section class="source" data-source=id aria-labelledby=labelled_by>
            <h2 id=heading>{move || title.get()}</h2>
            {move || status.get().map(|(state, text)| view! {
                <p class=format!("message {state}") data-source-state=state hidden=state == "success">{text}</p>
            })}
            {children()}
        </section>
    }
}

#[component]
pub fn ControlValueRow(
    point: &'static str,
    label_key: String,
    label: Signal<String>,
    text: Signal<String>,
    #[prop(optional_no_strip)] edit_value: Option<Callback<RwSignal<bool>, AnyView>>,
) -> impl IntoView {
    let editing = RwSignal::new(false);
    let engaged = RwSignal::new(false);
    let toggle = Callback::new(move |_: ()| toggle_editor(editing, engaged));
    view! {
        <tr data-point=point>
            <th scope="row"><EditableLabel value=label label_key=label_key /></th>
            <ValueCell
                value=ViewFn::from(move || view! { <span class="text">{move || text.get()}</span> })
                actions=ViewFn::from(move || edit_value.map(|_| view! {
                    <DatapointActions>
                        <EditValueButton name=label expanded=editing.into() on_click=toggle />
                    </DatapointActions>
                }))
                editor=ViewFn::from(move || view! {
                    <Show when=move || editing.get()>
                        {edit_value.map(|edit| edit.run(engaged))}
                    </Show>
                })
            />
        </tr>
    }
}

/// Keeps the editor and its level prompt in sync with access and connection changes.
#[derive(Clone, Copy)]
pub struct LevelledEditState {
    editing: RwSignal<bool>,
    asking: RwSignal<bool>,
    engaged: RwSignal<bool>,
    allowed: Signal<bool>,
    blocked: Signal<bool>,
}

impl LevelledEditState {
    pub fn new(allowed: Signal<bool>, blocked: Signal<bool>) -> Self {
        let editing = RwSignal::new(false);
        let asking = RwSignal::new(false);
        let engaged = RwSignal::new(false);
        Effect::new(move |_| {
            if blocked.get() {
                asking.set(false);
                if !engaged.get() { editing.set(false); }
            } else if allowed.get() {
                asking.set(false);
            } else {
                editing.set(false);
            }
        });
        Self { editing, asking, engaged, allowed, blocked }
    }
}

#[component]
pub fn LevelledValueCell(
    name: Signal<String>,
    needed: Signal<Option<Level>>,
    state: LevelledEditState,
    value: ViewFn,
    history: ViewFn,
    edit_value: Callback<RwSignal<bool>, AnyView>,
) -> impl IntoView {
    let LevelledEditState { editing, asking, engaged, allowed, blocked } = state;
    let actions = move || {
        let needed = needed.get()?;
        let button = NodeRef::<leptos::html::Button>::new();
        let level_note = move || tf("ui.level.write_needs", &[("level", needed.name())]);
        let tip = Signal::derive(move || if allowed.get() { t("row.edit_tip") } else { level_note() });
        let expanded = Signal::derive(move || if allowed.get() { editing.get() } else { asking.get() });
        let edit = Callback::new(move |_: ()| {
            if allowed.get_untracked() {
                toggle_editor(editing, engaged);
            } else {
                asking.update(|open| *open = !*open);
            }
        });
        let switch = Callback::new(move |_: ()| {
            asking.set(false);
            set_level(needed);
            editing.set(true);
        });
        let history = history.run();
        Some(view! {
            <DatapointActions>
                <EditValueButton name=name tip=tip expanded=expanded on_click=edit anchor=button disabled=blocked />
                {history}
            </DatapointActions>
            <Popover anchor=button open=asking.into() on_dismiss=Callback::new(move |_: ()| asking.set(false)) label=name closable=Signal::derive(|| true)>
                <LevelSwitchNotice
                    message=Signal::derive(level_note)
                    label=Signal::derive(move || tf("ui.level.switch_to", &[("level", needed.name())]))
                    on_switch=switch />
            </Popover>
        })
    };
    view! {
        <ValueCell value=value actions=ViewFn::from(move || {
            let actions = actions.clone();
            view! { {actions} }
        })
            editor=ViewFn::from(move || view! {
                <Show when=move || editing.get() && allowed.get()>
                    {edit_value.run(engaged)}
                </Show>
            })
        />
    }
}
