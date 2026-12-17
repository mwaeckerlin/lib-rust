use leptos::prelude::*;

#[component]
pub fn AdjustmentPage(heading: AnyView, children: Children) -> impl IntoView {
    view! {
        <section class="shift-page">
            <header class="with-help" data-shift="settle">{heading}</header>
            <div class="adjustment-grid">{children()}</div>
        </section>
    }
}

#[component]
pub fn ReportedValue(text: String) -> impl IntoView {
    view! { <p class="reported">{text}</p> }
}

#[component]
pub fn EditableValue(value: ViewFn, label: Signal<String>, blocked: Signal<bool>, editing: RwSignal<bool>) -> impl IntoView {
    view! {
        <span>{value.run()}</span>
        <button type="button" disabled=move || blocked.get() aria-expanded=move || editing.get().to_string()
            on:click=move |_| editing.update(|shown| *shown = !*shown)>{move || label.get()}</button>
    }
}

#[component]
pub fn AdjustmentPanel(heading: String, title: Signal<String>, children: Children) -> impl IntoView {
    view! {
        <section class="adjustment-panel">
            <h2 id=heading>{move || title.get()}</h2>
            {children()}
        </section>
    }
}

#[component]
pub fn Adjustment(heading: AnyView, children: Children) -> impl IntoView {
    view! {
        <section class="adjustment">
            <header class="with-help">{heading}</header>
            {children()}
        </section>
    }
}

#[derive(Clone, Copy)]
pub struct StepperAction {
    pub label: Signal<String>,
    pub disabled: Signal<bool>,
    pub on_click: Callback<()>,
}

#[component]
pub fn Stepper(
    labelled_by: String,
    value: Signal<String>,
    decrease: StepperAction,
    increase: StepperAction,
    apply: StepperAction,
    apply_button: NodeRef<leptos::html::Button>,
) -> impl IntoView {
    view! {
        <div class="stepper" role="group" aria-labelledby=labelled_by>
            <button type="button" class="down" disabled=move || decrease.disabled.get() on:click=move |_| decrease.on_click.run(())>
                {move || decrease.label.get()}
            </button>
            <output class="stepper-value" aria-live="polite">{move || value.get()}</output>
            <button type="button" class="up" disabled=move || increase.disabled.get() on:click=move |_| increase.on_click.run(())>
                {move || increase.label.get()}
            </button>
            <button type="button" class="primary apply" node_ref=apply_button disabled=move || apply.disabled.get()
                on:click=move |_| apply.on_click.run(())>
                {move || apply.label.get()}
            </button>
        </div>
    }
}
