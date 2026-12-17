use crate::{actions::EditValueButton, board::EditableLabel, editors::ValueCell};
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
    let toggle = Callback::new(move |_: ()| {
        if !(editing.get_untracked() && engaged.get_untracked()) {
            editing.update(|open| *open = !*open);
        }
    });
    view! {
        <tr data-point=point>
            <th scope="row"><EditableLabel value=label label_key=label_key /></th>
            <ValueCell
                value=ViewFn::from(move || view! { <span class="text">{move || text.get()}</span> })
                actions=ViewFn::from(move || edit_value.map(|_| view! {
                    <span class="row-actions">
                        <EditValueButton name=label expanded=editing.into() on_click=toggle />
                    </span>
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
